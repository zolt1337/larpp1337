#define PT_FIXED_COUNTS
#include "pt_common.hlsli"

Texture2D<float4>   in_stock : register(t2);
RWTexture2D<float4> gi_out   : register(u0);

#define OCCLUDER_RAY (RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES | RAY_FLAG_CULL_NON_OPAQUE | RAY_FLAG_CULL_BACK_FACING_TRIANGLES | RAY_FLAG_ACCEPT_FIRST_HIT_AND_END_SEARCH)

static const uint  DIFFUSE_MASK = 0x58u;
static const float CONTACT_NEAR = 0.05;
static const float CONTACT_FADE_START = 60.0;
static const float CONTACT_FADE_END = 100.0;
static const float CONTACT_FLOOR = 0.6;

static const uint STAT_HIT = 0u;
static const uint STAT_MISS = 1u;
static const uint STAT_TOTAL = 2u;

float Reach(float u) {
    return lerp(CONTACT_NEAR, gi_radius, 0.5 - sin(asin(1.0 - 2.0 * u) / 3.0));
}

bool Occluded(float3 origin, float3 dir, float reach) {
    RayQuery<OCCLUDER_RAY> query;
    query.TraceRayInline(near_scene, RAY_FLAG_NONE, DIFFUSE_MASK, MakeRay(origin, dir, RAY_START, reach));
    // This query skips procedural and non-opaque primitives, so no candidate can suspend it.
    query.Proceed();
    return query.CommittedStatus() == COMMITTED_TRIANGLE_HIT;
}

#ifdef PT_AO_FILTERED
struct ContactSample {
    float4 stock;
    float3 P;
    float3 Ns;
    float3 Ng;
    float kept;
};

void ContactAo(uint2 px, out ContactSample value) {
    value = (ContactSample)0;
#else
[RootSignature(PT_ROOT)]
[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    uint2 px = id.xy;
    if (any(px >= size)) return;
#endif
    float4 stock = in_stock.Load(int3(px, 0));
    float depth = DepthAt(px);
#ifdef PT_AO_FILTERED
    value.stock = stock;
#else
    gi_out[px] = stock;
#endif
    if (IsSky(depth) || LeftOfDivider(px)) return;
    if (gi_override == OVERRIDE_ZERO) {
#ifdef PT_AO_FILTERED
        value.stock.rgb = 0.0;
#else
        gi_out[px] = float4(0.0, 0.0, 0.0, stock.a);
#endif
        return;
    }
    if (gi_override != 0u) return;
    float z = LinearZ(depth);
    float3 P = Position(px, z);
    float strength = gi_strength * (1.0 - smoothstep(CONTACT_FADE_START, CONTACT_FADE_END, length(P)));
    if (!(strength > 0.0)) return;
    float3 Ns = DecodeTitleNormal(in_normal.Load(int3(px, 0)).yzw);
    float3 Ng = GeometricNormal(px, z, P, Ns);
    float3 origin = BiasedOrigin(P, Ng, z);
    float3 t, bt;
    Basis(Ns, t, bt);
    uint state = SeedPixel(px, frame_index ^ 0x9E3779B9u);
    uint seed_x = NextUint(state);
    uint2 seeds = uint2(seed_x, NextUint(state));
    uint samples = clamp(spp, 1u, 8u);
    uint hits = 0u;
    for (uint i = 0u; i < samples; ++i) {
        float3 dir = CosineHemisphere(Ns, t, bt, OwenSobol16(i, seeds));
        float reach = Reach((float(i) + ToUnit(NextUint(state))) / float(samples));
        if (dot(dir, Ng) > 0.0 && Occluded(origin, dir, reach)) ++hits;
    }
    float open = 1.0 - float(hits) / float(samples);
    float kept = max(lerp(1.0, MultiBounce(open, bounce_albedo), strength), CONTACT_FLOOR);
#ifdef PT_AO_FILTERED
    value.P = P;
    value.Ns = Ns;
    value.Ng = Ng;
    value.kept = kept;
#else
    gi_out[px] = float4(stock.rgb * kept, stock.a);
#endif
    if (Counts(px)) {
        uint counts[STAT_WORDS] = (uint[STAT_WORDS])0;
        counts[STAT_HIT] = hits;
        counts[STAT_MISS] = samples - hits;
        counts[STAT_TOTAL] = samples;
        AddCounts(counts);
    }
}

#ifdef PT_AO_FILTERED
// Resolve only the scalar contact factor. Zero means no trace (CONTACT_FLOOR > 0).
groupshared float4 tileSurface[64];
groupshared float3 tileNormal[64];

float ResolveContact(uint2 local, ContactSample value) {
    // Tent kernel, normalized over compatible surfaces only. Limit both the
    // normal distance to the tangent plane and the world-space footprint.
    float distanceToEye = length(value.P);
    float pixelWidth = 2.0 * distanceToEye * max(inv_size.x * length(ray_x), inv_size.y * length(ray_y));
    float maxSpan = max(0.012, 3.0 * pixelWidth);
    float planeWidth = max(0.0015, 0.6 * pixelWidth);
    // Accumulate differences to keep constant visibility exactly unchanged,
    // even when a reciprocal approximation would round down to the next half.
    float2 sum = float2(0.0, 4.0);
    [unroll] for (int dy = -1; dy <= 1; dy++) {
        [unroll] for (int dx = -1; dx <= 1; dx++) {
            if (dx == 0 && dy == 0) continue;
            uint2 q = uint2(int2(local) + int2(dx, dy));
            if (any(q >= 8u)) continue;
            uint idx = q.x + 8u * q.y;
            float4 other = tileSurface[idx];
            if (other.w == 0.0) continue;
            float3 offset = other.xyz - value.P;
            float normalWeight = saturate((dot(value.Ns, tileNormal[idx]) - 0.90) * 12.5);
            float planeWeight = saturate(1.0 - abs(dot(offset, value.Ng)) / planeWidth);
            float spanWeight = saturate(2.0 - 2.0 * dot(offset, offset) / (maxSpan * maxSpan));
            float spatial = dx == 0 || dy == 0 ? 2.0 : 1.0;
            sum += spatial * normalWeight * planeWeight * spanWeight * float2(other.w - value.kept, 1.0);
        }
    }
    return clamp(value.kept + sum.x / sum.y, CONTACT_FLOOR, 1.0);
}

[RootSignature(PT_ROOT)]
[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID, uint3 local : SV_GroupThreadID, uint idx : SV_GroupIndex) {
    ContactSample s = (ContactSample)0;
    bool valid = all(id.xy < size);
    if (valid) ContactAo(id.xy, s);
    tileSurface[idx] = float4(s.P, s.kept);
    tileNormal[idx] = s.Ns;
    // Out-of-viewport lanes and bypasses must reach the same barrier.
    GroupMemoryBarrierWithGroupSync();
    if (!valid) return;
    if (s.kept > 0.0) s.stock.rgb *= ResolveContact(local.xy, s);
    gi_out[id.xy] = s.stock;
}
#endif
