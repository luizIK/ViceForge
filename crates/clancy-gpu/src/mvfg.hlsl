// mvfg.hlsl - clancy's own frame generation from the title's motion vectors and depth (crate::mvfg). Ported from the
// PS5 frame generator of the same title (ps5-mvfg fork, native/m3b3/mvfg.comp); the rules and their numbers were tuned
// there against real frames. One source, compiled once per pass with PASS defined.
//
// Convention: motion vectors in render pixels after the title's scale, pointing from frame B (the newer, t = 1) to
// frame A (the older, t = 0): A(p + m(p)) = B(p). Depth is kept as rz, 1 at the near plane and 0 at the far one
// (the title's own depth where it is inverted, else 1 - depth), so "farther" is "smaller" in every comparison.
//
// passes: 1 prep (B's motion dilated by nearest depth), 0 clear (keys and level 0, before each generated frame),
// 2 scatter keys (B's texels to time t, 2x2 footprint, the nearest wins), 3 scatter motion (the winners),
// 4 pyramid down (farthest valid child), 5 pyramid up (holes take the parent), 6 resolve at the picture's size;
// 7 the title's interface put back over a frame generated from pictures without it (crate::mvfg::interface).
//
// (ViceForge v7) Places at time t follow each point's own path in space, not a straight split of its screen path: a
// point coming at the camera covers more of its screen path late (Z_A / Z_B, carried in dil.w and the levels' w as
// 1 + Z_A/Z_B; 1 = unknown, the straight split). The resolve follows B's own filtered motion back from each place
// until it settles, so fast ground near the camera is not torn into blocks of one texel's motion.

cbuffer Constants : register(b0)
{
    uint2 rsz;      // the size of B's motion and depth in use (render pixels)
    uint2 rszA;     // A's
    uint2 osz;      // the picture's size
    float2 vscale;  // B's motion vectors to render pixels
    float2 vscaleA; // A's
    float t;        // this generated frame's time, 0 (A) to 1 (B)
    uint level;     // passes 4 and 5: the finer level of the two
    uint flags;
    float nearp;    // the near and far plane distances
    float farp;
    uint pad0;
};

// flags
#define F_DEPTH_INVERTED 1u
#define F_HDR 2u       // the picture is linear scRGB (half float), not display-encoded
#define F_SHOW_B 4u    // no history (first frame, reset): the generated frame is B
#define F_NOGAP 8u
#define F_NOEDGE 16u
#define F_NOSHADE 32u
#define F_NOCORE 64u
#define F_NOBOTH 128u
#define F_MVFLIP 256u  // the title's vectors point the other way
#define F_NOREFINE 512u  // (v7) no following of B's own motion in the resolve
#define F_NOPERSP 1024u  // (v7) the straight split of the screen path (as before v7)
#define F_NOV6 2048u     // (v7) ViceForge v5's shading rules instead of v6's
#define F_NOFRINGE 0x80000000u

Texture2D<float4> frameA : register(t0);
Texture2D<float4> frameB : register(t1);
Texture2D<float4> depthB : register(t2);
Texture2D<float4> mvB : register(t3);
Texture2D<float4> depthA : register(t4);
Texture2D<float4> mvA : register(t5);
RWTexture2D<float4> dil : register(u0);
RWBuffer<uint> keys : register(u1);
RWTexture2D<float4> lvl[7] : register(u2);
RWTexture2D<float4> outImg : register(u9);
SamplerState linearClamp : register(s0);

float rz_of(float d) { return (flags & F_DEPTH_INVERTED) != 0u ? d : 1.0 - d; }
float meters(float rz)
{
    const float n = min(nearp, farp), f = max(nearp, farp);
    const float far_inf = n / max(rz, 1e-9);
    const float finite = n * f / (n + max(rz, 0.0) * (f - n));
    return rz <= 0.0 ? 1e5 : ((f > 1e6 || f <= n) ? far_inf : finite);
}
float2 mv_of(Texture2D<float4> tex, int2 q, float2 s)
{
    const float2 m = tex.Load(int3(q, 0)).xy * s;
    return (flags & F_MVFLIP) != 0u ? -m : m;
}
float rzB(int2 q) { return rz_of(depthB.Load(int3(clamp(q, int2(0, 0), int2(rsz) - 1), 0)).x); }
float rzA(int2 q) { return rz_of(depthA.Load(int3(clamp(q, int2(0, 0), int2(rszA) - 1), 0)).x); }
float2 mB(int2 q) { return mv_of(mvB, clamp(q, int2(0, 0), int2(rsz) - 1), vscale); }
float2 mA(int2 q) { return mv_of(mvA, clamp(q, int2(0, 0), int2(rszA) - 1), vscaleA); }
// (ViceForge v7) B's motion filtered between texels, at a place in render pixels (texel centers at .5)
float2 mB_lin(float2 x)
{
    const float2 g = x - 0.5;
    const int2 i = int2(floor(g));
    const float2 f = g - float2(i);
    return lerp(lerp(mB(i), mB(i + int2(1, 0)), f.x), lerp(mB(i + int2(0, 1)), mB(i + int2(1, 1)), f.x), f.y);
}
// (ViceForge v7) the share of the path from B to A covered at time t: x_t = x_B + w m. A point moving straight in
// space with Z_A / Z_B = k is at w = k (1 - t) / (k (1 - t) + t); k = 1 (unknown, or wv = 1) is the straight 1 - t.
float wshare(float wv, float tt)
{
    const float k = wv > 1.0001 ? wv - 1.0 : 1.0;
    const float a = k * (1.0 - tt);
    return a / max(a + tt, 1e-6);
}

// Colors are worked on in "8-bit units", 0..255 of a display encoding (as stored for the title's 8-bit pictures, PQ
// for a linear HDR one), so every threshold means what it meant on the PS5. Shared by pass 1 (ViceForge v2) and pass 6.
float3 pq_encode(float3 lin)
{
    const float3 y = pow(max(lin * (80.0 / 10000.0), 0.0), 0.1593017578);
    return pow((0.8359375 + 18.8515625 * y) / (1.0 + 18.6875 * y), 78.84375);
}
float4 enc(float4 c) { return (flags & F_HDR) != 0u ? float4(pq_encode(c.rgb) * 255.0, c.a) : c * 255.0; }
float4 bilinear(Texture2D<float4> s, float2 q) { return enc(s.SampleLevel(linearClamp, q / float2(osz), 0.0)); }
float max3(float3 v) { return max(v.r, max(v.g, v.b)); }
float luma_of(float3 c) { return dot(c, float3(0.299, 0.587, 0.114)); }

#if PASS == 1 // ---------------- prep: dilate B's motion by nearest depth ----------------
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 o = int2(id.xy);
    if (o.x >= int(rsz.x) || o.y >= int(rsz.y))
        return;
    float bd = -1.0;
    float2 bm = float2(0.0, 0.0);
    for (int dy = -1; dy <= 1; ++dy)
        for (int dx = -1; dx <= 1; ++dx)
        {
            const int2 q = o + int2(dx, dy);
            const float d = rzB(q);
            if (d > bd)
            {
                bd = d;
                bm = mB(q);
            }
        }
    // An object's edge texels carry a mix of its motion and the background's; they scattered half-way into the gap
    // beside it as a streak in the object's color. Where something clearly farther is within 2 texels, take, of the
    // texels about as near as the nearest, the one whose motion differs most from that farther thing's.
    if (bd > 0.0 && (flags & F_NOEDGE) == 0u)
    {
        const int2 DIRS[8] = { int2(1, 0), int2(1, 1), int2(0, 1), int2(-1, 1), int2(-1, 0), int2(-1, -1), int2(0, -1), int2(1, -1) };
        float2 ms[17];
        float ds[17];
        float fd = 1e30;
        float2 fm = float2(0.0, 0.0);
        for (int i = 0; i < 17; ++i)
        {
            const int2 q = o + (i == 0 ? int2(0, 0) : DIRS[(i - 1) & 7] * (1 + ((i - 1) >> 3)));
            ms[i] = mB(q);
            ds[i] = rzB(q);
            if (i > 0 && max(ds[i], 0.0) < fd)
            {
                fd = max(ds[i], 0.0);
                fm = ms[i];
            }
        }
        const float zn = meters(bd), zf = meters(fd);
        if (zf > zn * 1.2 + 0.1)
        {
            float best = -1.0;
            for (int j = 0; j < 17; ++j)
                if (ds[j] > bd * 0.9)
                {
                    const float e = length(ms[j] - fm);
                    if (e > best)
                    {
                        best = e;
                        bm = ms[j];
                    }
                }
        }
    }
    // (ViceForge v2+v6) A farther texel that foreground dilation gave a nearer thing's motion keeps its own motion and
    // depth when comparing frame B against frame A shows the own vector matches the picture cleanly while the borrowed
    // foreground vector misses badly (v6 also covers fast road directly touching a car's rear bumper/tires where depth
    // ratio is under 1.2x).
    const float2 mo = mB(o);
    const float od = rzB(o);
    const float dm = length(bm - mo);
    const bool v6on = (flags & F_NOV6) == 0u;
    if (bd > 0.0 && ((dm > 1.0 && meters(od) > meters(bd) * 1.2 + 0.1) || (v6on && dm > 4.0 && od < bd)))
    {
        const float2 s1 = float2(osz) / float2(rsz);
        const float2 c1 = (float2(o) + 0.5) * s1;
        const float2 qo = c1 + mo * s1;
        const float2 qd = c1 + bm * s1;
        const float2 lim1 = float2(osz);
        if (all(qo >= float2(0.0, 0.0)) && all(qo < lim1) && all(qd >= float2(0.0, 0.0)) && all(qd < lim1))
        {
            const float3 cb = bilinear(frameB, c1).rgb;
            const float3 eo3 = abs(bilinear(frameA, qo).rgb - cb);
            const float3 ed3 = abs(bilinear(frameA, qd).rgb - cb);
            const float eo = max(eo3.r, max(eo3.g, eo3.b));
            const float ed = max(ed3.r, max(ed3.g, ed3.b));
            if (ed > 16.0 && eo + 6.0 < 0.5 * ed)
            {
                bm = mo;
                bd = od;
            }
        }
    }
    // (ViceForge v7) how much farther this point was in A than in B, from A's depth where its motion lands; only where
    // that is plausibly the same point (not something nearer hiding it in A, not the sky)
    float wv = 1.0;
    if (bd > 0.0 && (flags & F_NOPERSP) == 0u && length(bm) > 2.0)
    {
        const float2 qa = (float2(o) + 0.5 + bm) * (float2(rszA) / float2(rsz));
        if (all(qa >= float2(0.0, 0.0)) && all(qa < float2(rszA)))
        {
            const float zb = meters(bd);
            const float k = meters(rzA(int2(qa))) / max(zb, 1e-3);
            if (k > 0.6 && k < 1.8 && zb < 500.0)
                wv = 1.0 + k;
        }
    }
    dil[o] = float4(bm, max(bd, 0.0), wv);
}
#elif PASS == 0 // ---------------- clear: keys and level 0 ----------------
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 o = int2(id.xy);
    if (o.x >= int(rsz.x) || o.y >= int(rsz.y))
        return;
    keys[uint(o.y) * rsz.x + uint(o.x)] = 0u;
    lvl[0][o] = float4(0.0, 0.0, 0.0, 0.0);
}
#elif PASS == 2 || PASS == 3 // ---------------- scatter: B's texels to their place at time t ----------------
void splat(float2 pos, uint key, float4 v)
{
    const int2 f = int2(floor(pos));
    for (int j = 0; j < 4; ++j)
    {
        const int2 q = f + int2(j & 1, j >> 1);
        if (q.x < 0 || q.y < 0 || q.x >= int(rsz.x) || q.y >= int(rsz.y))
            continue;
        const uint i = uint(q.y) * rsz.x + uint(q.x);
#if PASS == 2
        uint was;
        InterlockedMax(keys[i], key, was);
#else
        if (keys[i] == key)
            lvl[0][q] = v;
#endif
    }
}
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 o = int2(id.xy);
    if (o.x >= int(rsz.x) || o.y >= int(rsz.y))
        return;
    const float4 v = dil[o];
    if (v.w < 0.5)
        return;
    // The nearest texel wins a place, but depth is B's, and the road just behind a car has come nearer since the time
    // being generated: (ViceForge v6) interpolate fast-approaching depth back toward A's depth at time t when A agrees
    // plausibly (stops fast road at 20 FPS from eating into the car's rear bumper), then depths within 20 % tie.
    uint key = 1u; // the sky (depth 0) still counts
    if (v.z > 0.0)
    {
        float rz_k = v.z;
        if (length(v.xy) > 6.0 && (flags & F_NOV6) == 0u)
        {
            const float2 qa_s = (float2(o) + 0.5 + v.xy) * (float2(rszA) / float2(rsz));
            if (all(qa_s >= float2(0.0, 0.0)) && all(qa_s < float2(rszA)))
            {
                const float da = rzA(int2(qa_s));
                if (da > 0.0 && da < v.z && da >= v.z * 0.45)
                    rz_k = lerp(da, v.z, t);
            }
        }
        const int q = max(int(floor((log2(rz_k) + 40.0) * 3.8018)), 0); // 1 / log2(1.2)
        key = ((uint(q) << 8) | uint(255 - min(int(length(v.xy)), 255))) + 1u;
    }
    splat(float2(o) + wshare(v.w, t) * v.xy, key, v);
}
#elif PASS == 4 // ---------------- pyramid down: each cell = its farthest valid child ----------------
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    uint sw, sh, dw, dh;
    lvl[level].GetDimensions(sw, sh);
    lvl[level + 1].GetDimensions(dw, dh);
    const int2 o = int2(id.xy);
    if (o.x >= int(dw) || o.y >= int(dh))
        return;
    float4 best = float4(0.0, 0.0, 0.0, 0.0);
    float bd = 1e30;
    for (int j = 0; j < 4; ++j)
    {
        const int2 q = o * 2 + int2(j & 1, j >> 1);
        if (q.x >= int(sw) || q.y >= int(sh))
            continue;
        const float4 v = lvl[level][q];
        if (v.w > 0.5 && v.z < bd)
        {
            bd = v.z;
            best = v;
        }
    }
    lvl[level + 1][o] = best;
}
#elif PASS == 5 // ---------------- pyramid up: a hole takes its parent ----------------
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    uint fw, fh, pw, ph;
    lvl[level].GetDimensions(fw, fh);
    lvl[level + 1].GetDimensions(pw, ph);
    const int2 o = int2(id.xy);
    if (o.x >= int(fw) || o.y >= int(fh))
        return;
    if (lvl[level][o].w > 0.5)
        return;
    const float4 p = lvl[level + 1][min(o / 2, int2(pw, ph) - 1)];
    if (p.w > 0.5)
        lvl[level][o] = p;
}
#elif PASS == 6 // ---------------- resolve: the generated frame at time t ----------------
float3 pq_decode(float3 e)
{
    const float3 p = pow(max(e, 0.0), 1.0 / 78.84375);
    return pow(max(p - 0.8359375, 0.0) / (18.8515625 - 18.6875 * p), 1.0 / 0.1593017578) * (10000.0 / 80.0);
}
float4 fetch(Texture2D<float4> s, int2 q) { return enc(s.Load(int3(clamp(q, int2(0, 0), int2(osz) - 1), 0))); }
float3 lp5(Texture2D<float4> s, float2 q)
{
    const int2 c = int2(q);
    float3 a = float3(0.0, 0.0, 0.0);
    for (int k = 0; k < 5; ++k)
    {
        const int2 off = k == 0 ? int2(0, 0) : int2((k & 1) != 0 ? 8 : -8, k > 2 ? 8 : -8);
        a += fetch(s, c + off).rgb;
    }
    return a / 5.0;
}
float4 out_of(float3 c, float a)
{
    if ((flags & F_HDR) != 0u)
        return float4(pq_decode(c / 255.0), a);
    return float4(saturate(c / 255.0), a / 255.0);
}
// is a texel next to this one clearly nearer than zP? (a background sample taken right beside something nearer
// carries its color: soft edges)
bool near_edge(bool inA_, int2 q, float zP)
{
    for (int k = 0; k < 4; ++k)
    {
        const int2 n = q + (k == 0 ? int2(1, 0) : k == 1 ? int2(-1, 0) : k == 2 ? int2(0, 1) : int2(0, -1));
        if (meters(inA_ ? rzA(n) : rzB(n)) < zP * 0.8 - 0.1)
            return true;
    }
    return false;
}
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 p = int2(id.xy);
    if (p.x >= int(osz.x) || p.y >= int(osz.y))
        return;
    if ((flags & F_SHOW_B) != 0u)
    {
        outImg[p] = frameB.Load(int3(p, 0));
        return;
    }
    const float2 sc = float2(osz) / float2(rsz);
    const float2 scA = float2(osz) / float2(rszA);
    const int2 r = clamp(int2(float2(p) / sc), int2(0, 0), int2(rsz) - 1);
    float4 v = lvl[0][r];
    // no motion found at any pyramid level (a band wider than the coarsest cell where the scene enters the frame while
    // turning): B's own motion here
    if (v.w < 0.5)
        v = float4(mB(r), rzB(r), 1.0);
    const bool hole = keys[uint(r.y) * rsz.x + uint(r.x)] == 0u;
    // A gap because B's part has left the frame, not because something covers it (at speed: a line and a box along the
    // bottom and right): B's own motion continued past the frame edge, followed back to the last place inside the frame.
    bool offB = false;
    if (hole && (flags & F_NOCORE) == 0u)
    {
        float2 M = v.xy;
        const float2 pr = (float2(p) + 0.5) / sc, rlim = float2(rsz);
        for (int it = 0; it < 4 && !offB; ++it)
        {
            const float2 d = (1.0 - t) * M;
            float2 q = pr - d;
            const bool out_ = !(all(q >= float2(0.0, 0.0)) && all(q < rlim));
            if (out_)
            {
                float s = 1.0;
                if (q.x < 0.5)
                    s = min(s, (pr.x - 0.5) / max(d.x, 1e-3));
                if (q.x > rlim.x - 0.5)
                    s = min(s, (pr.x - (rlim.x - 0.5)) / min(d.x, -1e-3));
                if (q.y < 0.5)
                    s = min(s, (pr.y - 0.5) / max(d.y, 1e-3));
                if (q.y > rlim.y - 0.5)
                    s = min(s, (pr.y - (rlim.y - 0.5)) / min(d.y, -1e-3));
                q = pr - max(s, 0.0) * d;
            }
            const int2 iq = clamp(int2(q), int2(0, 0), int2(rsz) - 1);
            const float2 n = mB(iq);
            if (out_ && length(n - M) < 0.25 * length(M) + 2.0)
            {
                offB = true;
                v.xyz = float3(n, rzB(iq));
            }
            M = n;
        }
    }
    // A gap (nothing of B lands here: it was hidden in B, so it is background). The pyramid's fill often hands it the
    // motion of the object that left, a block-shaped ghost beside the character on camera turns. Candidates: that fill,
    // then A's own motion followed to this place; a candidate is valid when A, where it lands, moves the way it
    // assumes; of the valid ones the farthest wins.
    if (hole && !offB && (flags & F_NOGAP) == 0u)
    {
        float2 cm = v.xy;
        float3 best = v.xyz, near_ = v.xyz;
        float best_z = -1.0, near_r = 1e30;
        for (int it = 0; it < 5; ++it)
        {
            const float2 q = ((float2(p) + 0.5) / sc + t * cm) * (sc / scA);
            const bool in_ = all(q >= float2(0.0, 0.0)) && all(q < float2(rszA));
            const int2 iq = clamp(int2(q), int2(0, 0), int2(rszA) - 1);
            const float2 am = mA(iq);
            const float ad = rzA(iq);
            const float rr = length(am - cm);
            if (in_ && rr < near_r)
            {
                near_r = rr;
                near_ = float3(cm, ad);
            }
            if (in_ && rr < max(2.0, 0.25 * length(cm)) && meters(ad) > best_z)
            {
                best_z = meters(ad);
                best = float3(cm, ad);
            }
            cm = am;
        }
        v.xyz = best_z >= 0.0 ? best : near_;
    }
    // (ViceForge v7) this place's share of the path from B to A (a gap's motion is A's, followed by the straight split)
    const float ws = hole ? 1.0 - t : wshare(v.w, t);
    // (ViceForge v7) The motion that landed here is that of the one texel of B that won this place; on ground rushing at
    // the camera the next texel's differs by pixels, which tore road markings into blocks. Follow B's own motion,
    // filtered, back from this place (x_B = x - w m(x_B)) while it settles on the same surface.
    if (!hole && !offB && (flags & F_NOREFINE) == 0u)
    {
        const float2 pr = (float2(p) + 0.5) / sc;
        float2 mm = v.xy;
        for (int it = 0; it < 3; ++it)
        {
            const float2 xb = pr - ws * mm;
            if (!(all(xb >= float2(0.5, 0.5)) && all(xb <= float2(rsz) - 0.5)))
                break;
            const float2 mn = mB_lin(xb);
            if (length(mn - mm) > 0.25 * length(mm) + 1.5)
                break;
            mm = mn;
        }
        const float2 xs = clamp(pr - ws * mm, float2(0.0, 0.0), float2(rsz) - 1.0);
        if (abs(rzB(int2(xs)) - v.z) <= 0.15 * v.z)
            v.xy = mm;
    }
    const float2 m = v.xy * sc;
    const float2 c = float2(p) + 0.5;
    const float2 qA = c + (1.0 - ws) * m;
    const float2 qB = c - ws * m;
    const float4 cA = bilinear(frameA, qA);
    const float4 cB = bilinear(frameB, qB);
    const float2 lim = float2(osz);
    const bool inA = all(qA >= float2(0.0, 0.0)) && all(qA < lim);
    const bool inB = all(qB >= float2(0.0, 0.0)) && all(qB < lim);
    const bool off_edge_B = offB || !inB;
    bool visA = inA;
    float softA = 1.0; // A's share, lowered step by step as A's own motion disagrees (a hard switch showed as outlines)
    float2 mA_land = float2(1e4, 1e4); // A's own motion where the A sample lands (unknown: huge)
    const bool visB0 = !hole && inB;
    if (visA)
    {
        // is the point hidden in A by something nearer, or did A show something much farther there?
        const int2 ra = clamp(int2(qA / scA), int2(0, 0), int2(rszA) - 1);
        mA_land = mA(ra);
        const float zA = meters(rzA(ra)), zP = meters(v.z);
        // the far limit grows with the motion: a road rushing at the camera is 2-3 m farther in A than in B
        const float far_k = (flags & F_NOCORE) == 0u ? length(m) / 150.0 : 0.0;
        visA = zA > zP * 0.97 - 0.05 && zA < zP * (1.3 + far_k) + 1.0;
        // a car's bumper and the road under it are almost equally far: compare A's own motion there too
        if (visA && visB0)
        {
            const float lim_m = max(4.0, 0.6 * length(v.xy));
            softA = 1.0 - saturate((length(mA_land - v.xy) - lim_m) / (0.5 * lim_m));
        }
    }
    const float dA0 = rzA(int2(float2(p) / scA));
    bool visB = visB0;
    // the character's outline as a hairline in the sky on both sides on camera turns: one sample lands right beside
    // the character in its frame and carries the soft edge; the other frame has a clean sample: use that one alone
    if (visA && visB && (flags & F_NOFRINGE) == 0u)
    {
        const float zE = meters(v.z);
        const bool eA = near_edge(true, int2(qA / scA), zE);
        const bool eB = near_edge(false, int2(qB / sc), zE);
        if (eA && !eB)
            visA = false;
        else if (eB && !eA)
            visB = false;
    }
    // near the edge of the frame a sample fades out, so the line where one frame stops having the scene does not show
    const float few = (flags & F_NOCORE) == 0u ? 200.0 : 48.0;
    const float fA = saturate(min(min(qA.x, lim.x - qA.x), min(qA.y, lim.y - qA.y)) / few);
    const float fB = saturate(min(min(qB.x, lim.x - qB.x), min(qB.y, lim.y - qB.y)) / few);
    const float shA = visA ? (1.0 - t) * softA * max(fA, 0.02) : 0.0;
    const float shB = visB ? t * max(fB, 0.02) : 0.0;
    // neither usable: if only one of the two samples is inside the frame, take that one
    const float wNone = inA != inB ? (inA ? 1.0 : 0.0) : 1.0 - t;
    const float wA = (shA + shB) > 0.0 ? shA / (shA + shB) : wNone;
    float4 o = cA * wA + cB * (1.0 - wA);
    const float4 a0 = fetch(frameA, p), b0 = fetch(frameB, p);
    const float3 dd = abs(a0.rgb - b0.rgb);
    const float du = max(dd.r, max(dd.g, dd.b));
    // (ViceForge v6) Shading that stays in place on screen while the ground under it moves (the car's shadow, contact
    // strip, taillight glow):
    //  - When both warped samples are valid and disagree, prefer the warped sample whose illumination matches the
    //    stationary place instead of blurring with unwarped frames.
    //  - In the car's rear disocclusion cone (wA <= 0.05), keep crisp warped road cB and transfer only genuine
    //    stationary shadow darkening or brake-light glow relative to the local road around qB (eliminates the large
    //    car-shaped box and preserved crosswalks/highway markings).
    //  - On single-A edge strips (including the 2x2-splat rim where !hole && !inB), scale the stationarity tolerance
    //    with the shadow disagreement and prefer crisp b0 over double-exposed a0/b0 when on moving road.
    if ((flags & F_NOSHADE) != 0u)
    {
    }
    else if ((flags & F_NOV6) != 0u) // (ViceForge v7) v5's rules: the same place in both frames where the shading stays
    {
        bool want = false;
        float kdis = 1.0;
        if (visA && visB && wA > 0.05 && wA < 0.95 && (flags & (F_NOCORE | F_NOBOTH)) == 0u)
        {
            kdis = saturate((max3(abs(cA.rgb - cB.rgb)) - 10.0) / 10.0);
            if (min(fA, fB) < 1.0)
                kdis = max(kdis, saturate((abs(wA - 0.5) * 2.0 - 0.1) / 0.8));
            want = kdis > 0.0;
        }
        else if (wA <= 0.05 && !hole && inA && inB)
            want = length(mA_land) * sc.x < 16.0;
        else if (wA >= 0.95 && (hole || !inB) && inA)
        {
            want = !inB;
            if (inB)
            {
                const float2 mBq = mB(int2(qB / sc));
                want = length(mBq - v.xy) < 0.35 * length(v.xy) + 2.0;
                if (!want && (flags & F_NOCORE) == 0u)
                {
                    const float2 u = c - (1.0 - t) * mBq * sc;
                    want = !(all(u >= float2(0.0, 0.0)) && all(u < lim));
                }
            }
        }
        if (want)
        {
            const float3 A0 = lp5(frameA, float2(p)), B0 = lp5(frameB, float2(p));
            const float kst = kdis * (1.0 - saturate((max3(abs(A0 - B0)) - 6.0) / 6.0));
            if (kst > 0.0 && (flags & F_NOCORE) == 0u)
                o.rgb = lerp(o.rgb, a0.rgb * (1.0 - t) + b0.rgb * t, kst);
            else if (kst > 0.0)
            {
                const float3 Aw = lp5(frameA, qA), Bw = lp5(frameB, qB);
                o.rgb = clamp(o.rgb + kst * ((A0 * (1.0 - t) + B0 * t) - (Aw * wA + Bw * (1.0 - wA))), 0.0, 255.0);
            }
        }
    }
    else
    {
        if (visA && visB && wA > 0.05 && wA < 0.95 && (flags & (F_NOCORE | F_NOBOTH)) == 0u)
        {
            const float3 dw3 = abs(cA.rgb - cB.rgb);
            float kdis = saturate((max3(dw3) - 10.0) / 10.0);
            if (min(fA, fB) < 1.0)
                kdis = max(kdis, saturate((abs(wA - 0.5) * 2.0 - 0.1) / 0.8));
            if (kdis > 0.0)
            {
                const float3 A0 = lp5(frameA, float2(p)), B0 = lp5(frameB, float2(p));
                const float3 S0 = A0 * (1.0 - t) + B0 * t;
                const float d0m = max3(abs(A0 - B0));
                const float3 Aw = lp5(frameA, qA), Bw = lp5(frameB, qB);
                const float errA = max3(abs(Aw - S0));
                const float errB = max3(abs(Bw - S0));
                float kpick = 0.0;
                if (errB + 12.0 < 0.5 * errA)
                {
                    const float d0_lim = max(10.0, min(22.0, 0.25 * errA));
                    kpick = kdis * saturate((errA - errB - 12.0) / 16.0) * (1.0 - saturate((d0m - d0_lim) / 12.0));
                    o.rgb = lerp(o.rgb, cB.rgb, kpick);
                }
                else if (errA + 12.0 < 0.5 * errB)
                {
                    const float d0_lim = max(10.0, min(22.0, 0.25 * errB));
                    kpick = kdis * saturate((errB - errA - 12.0) / 16.0) * (1.0 - saturate((d0m - d0_lim) / 12.0));
                    o.rgb = lerp(o.rgb, cA.rgb, kpick);
                }
                if (kpick < 0.99)
                {
                    const float kst = kdis * (1.0 - kpick) * (1.0 - saturate((d0m - 6.0) / 6.0));
                    if (kst > 0.0)
                        o.rgb = lerp(o.rgb, a0.rgb * (1.0 - t) + b0.rgb * t, kst);
                }
            }
        }
        else if (wA <= 0.05 && !hole && inA && inB && length(mA_land) * sc.x < 16.0)
        {
            const float3 A0 = lp5(frameA, float2(p)), B0 = lp5(frameB, float2(p));
            const float d0m = max3(abs(A0 - B0));
            const float kst_stat = 1.0 - saturate((d0m - 8.0) / 8.0);
            if (kst_stat > 0.0)
            {
                const int2 qb_i = int2(qB);
                const float v_len = length(v.xy);
                float3 c5[5];
                float l5[5];
                c5[0] = fetch(frameB, qb_i).rgb;
                l5[0] = luma_of(c5[0]);
                const int2 OFF5[4] = { int2(32, 0), int2(-32, 0), int2(0, 32), int2(0, -32) };
                for (int k5 = 0; k5 < 4; ++k5)
                {
                    const int2 q5 = qb_i + OFF5[k5];
                    const int2 r5 = clamp(int2(float2(q5) / sc), int2(0, 0), int2(rsz) - 1);
                    const bool same_road = length(mB(r5) - v.xy) < 0.5 * v_len + 4.0;
                    c5[k5 + 1] = same_road ? fetch(frameB, q5).rgb : c5[0];
                    l5[k5 + 1] = luma_of(c5[k5 + 1]);
                }
                // Exact 5-element sort by luminance -> c5[1] = 2nd darkest (rLo), c5[3] = 2nd brightest (rHi).
                for (int pass5 = 0; pass5 < 4; ++pass5)
                    for (int j5 = 0; j5 < 4 - pass5; ++j5)
                        if (l5[j5] > l5[j5 + 1])
                        {
                            const float tl = l5[j5];
                            l5[j5] = l5[j5 + 1];
                            l5[j5 + 1] = tl;
                            const float3 tc = c5[j5];
                            c5[j5] = c5[j5 + 1];
                            c5[j5 + 1] = tc;
                        }
                const float3 rLo = c5[1], rHi = c5[3];
                const float3 S0 = A0 * (1.0 - t) + B0 * t;
                const float lS0 = luma_of(S0), lLo = luma_of(rLo), lHi = luma_of(rHi);
                const bool all_darker = all(S0 <= rLo + 6.0);
                const float k_dark = all_darker ? kst_stat * saturate((lLo - lS0 - 14.0) / 14.0) : 0.0;
                if (k_dark > 0.0)
                {
                    const float3 ratio = clamp((S0 + 2.0) / (rLo + 2.0), float3(0.12, 0.12, 0.12), float3(1.0, 1.0, 1.0));
                    o.rgb = lerp(o.rgb, o.rgb * ratio, k_dark);
                }
                const bool all_brighter = lHi < 70.0 && all(S0 >= rHi - 6.0);
                const float3 lit_gap = S0 - rHi;
                const float k_lit = all_brighter ? kst_stat * saturate((max3(lit_gap) - 14.0) / 14.0) : 0.0;
                if (k_lit > 0.0)
                    o.rgb = clamp(o.rgb + max(lit_gap, float3(0.0, 0.0, 0.0)) * k_lit, 0.0, 255.0);
            }
        }
        else if (wA >= 0.95 && (hole || !inB) && inA)
        {
            bool wantC = !inB;
            if (inB)
            {
                const float2 mBq = mB(int2(qB / sc));
                wantC = length(mBq - v.xy) < 0.35 * length(v.xy) + 2.0;
                // B moves faster there than the guess: followed with B's own motion, this place is past the frame edge
                if (!wantC && (flags & F_NOCORE) == 0u)
                {
                    const float2 u = c - (1.0 - t) * mBq * sc;
                    wantC = !(all(u >= float2(0.0, 0.0)) && all(u < lim));
                }
            }
            if (wantC)
            {
                const float3 A0 = lp5(frameA, float2(p)), B0 = lp5(frameB, float2(p));
                const float3 S0 = A0 * (1.0 - t) + B0 * t;
                const float d0m = max3(abs(A0 - B0));
                const float3 Aw = lp5(frameA, qA);
                const float dw_a = max3(abs(Aw - S0));
                const float kdis_a = saturate((dw_a - 10.0) / 10.0);
                const float d0_lo = !inB ? max(6.0, min(20.0, 0.28 * dw_a)) : 6.0;
                const float d0_hi = !inB ? max(6.0, min(14.0, 0.20 * dw_a)) : 6.0;
                const float kst_a = kdis_a * (1.0 - saturate((d0m - d0_lo) / d0_hi));
                if (kst_a > 0.0 && (flags & F_NOCORE) == 0u)
                {
                    const float3 fill_c = (!inB && length(mB(r)) * sc.x > 16.0) ? b0.rgb : (a0.rgb * (1.0 - t) + b0.rgb * t);
                    o.rgb = lerp(o.rgb, fill_c, kst_a);
                }
                else if (kst_a > 0.0)
                    o.rgb = clamp(o.rgb + kst_a * (S0 - Aw), 0.0, 255.0);
            }
        }
    }
    // (ViceForge v6) B's part is past the frame edge (including the 2x2-splat rim where !hole && !inB, which previously
    // leaked a 2-px horizontal black bar of car bumper across the road) and A lands on or right beside something
    // stationary on screen (the car): fill cleanly from B's crisp road at this place with a soft rim feather.
    if (off_edge_B && inA && (flags & F_NOV6) != 0u)
    {
        // (v5, with v6's edge fix) B's part past the frame edge and A on something that stays on screen (the car):
        // neither frame has this place, so the same place in both
        if (length(mA_land) * sc.x < 24.0 && length(mA_land - v.xy) > 0.6 * length(v.xy))
            o = a0 * (1.0 - t) + b0 * t;
    }
    else if (off_edge_B && inA)
    {
        const float mv_px = length(v.xy) * sc.x;
        const float mv_fast = saturate((mv_px - 18.0) / 14.0);
        float k_car = 0.0;
        if (length(mA_land) * sc.x < 24.0 && length(mA_land - v.xy) > 0.6 * length(v.xy))
            k_car = 1.0;
        else if (mv_fast > 0.0)
        {
            const int2 ra_c = clamp(int2(qA / scA), int2(0, 0), int2(rszA) - 1);
            const float sp1 = min(
                min(length(mA(ra_c + int2(1, 0))), length(mA(ra_c + int2(-1, 0)))),
                min(length(mA(ra_c + int2(0, 1))), length(mA(ra_c + int2(0, -1))))
            ) * sc.x;
            if (sp1 < 24.0)
                k_car = mv_fast;
            else
            {
                const float sp2 = min(
                    min(length(mA(ra_c + int2(2, 0))), length(mA(ra_c + int2(-2, 0)))),
                    min(length(mA(ra_c + int2(0, 2))), length(mA(ra_c + int2(0, -2))))
                ) * sc.x;
                if (sp2 < 24.0)
                    k_car = 0.5 * mv_fast;
            }
        }
        if (k_car > 0.0)
        {
            const float4 fill_off = length(mB(r)) * sc.x > 16.0 ? b0 : (a0 * (1.0 - t) + b0 * t);
            o = lerp(o, fill_off, k_car);
        }
    }
    // a thin near thing (a pole, a wire) passing between its places in A and B: both frames show the far background
    const float z0 = min(meters(dA0), meters(rzB(r)));
    const bool thin = visA && visB && z0 > 15.0 && meters(v.z) < z0 * 0.9;
    // text that is not in the title's interface plane (subtitles): the place and at least three of its four neighbors
    // 2 px away unchanged between A and B
    bool text_here = false;
    if (du < 2.5 && length(m) > 2.0 && !thin)
    {
        int ns = 0;
        float st = 0.0;
        for (int k = 0; k < 4; ++k)
        {
            const int2 n = p + (k == 0 ? int2(2, 0) : k == 1 ? int2(-2, 0) : k == 2 ? int2(0, 2) : int2(0, -2));
            const float3 na = fetch(frameA, n).rgb;
            const float3 dn = abs(na - fetch(frameB, n).rgb);
            ns += max(dn.r, max(dn.g, dn.b)) < 2.5 ? 1 : 0;
            const float3 sn = abs(na - a0.rgb);
            st = max(st, max(sn.r, max(sn.g, sn.b)));
        }
        text_here = ns >= 3;
        // (ViceForge v4+v6) A flat surface keeps what real frames carry into it when clearly different from the
        // stationary pixel itself (night lights/shadows in v4; moving road markings in the car's rear disocclusion cone
        // in v6, guarded by a 4-px flatness check so subtitle interiors are never touched).
        if (text_here && st <= 24.0 && max3(a0.rgb) >= 1.5)
        {
            const float dpt_m = max3(abs(o.rgb - (a0.rgb + b0.rgb) * 0.5));
            if (visA && visB)
            {
                if (max3(abs(cA.rgb - cB.rgb)) < 16.0 && dpt_m > 24.0)
                    text_here = false;
            }
            else if ((flags & F_NOV6) == 0u && visB && wA <= 0.05 && inA && length(mA_land) * sc.x < 16.0 && max3(a0.rgb) < 180.0 && dpt_m > 24.0)
            {
                float st4 = 0.0;
                for (int k4 = 0; k4 < 4; ++k4)
                {
                    const int2 n4 = p + (k4 == 0 ? int2(4, 0) : k4 == 1 ? int2(-4, 0) : k4 == 2 ? int2(0, 4) : int2(0, -4));
                    st4 = max(st4, max3(abs(fetch(frameA, n4).rgb - a0.rgb)));
                }
                if (st4 <= 24.0)
                    text_here = false;
            }
        }
    }
    if (text_here)
        o = (a0 + b0) * 0.5;
    // overlays the vectors do not describe: both warped samples valid but clearly disagreeing while the same place
    // barely changed -> the same place (v6: only when o itself still disagrees, so shadow-matched cA/cB is kept).
    else if (visA && visB && !thin)
    {
        const float dw = max3(abs(cA.rgb - cB.rgb));
        const float do_avg = max3(abs(o.rgb - (a0.rgb * (1.0 - t) + b0.rgb * t)));
        if (du < 0.25 * dw && du < 24.0 && dw > 48.0 && (do_avg > 24.0 || (flags & F_NOV6) != 0u))
            o = a0 * (1.0 - t) + b0 * t;
    }
    outImg[p] = out_of(o.rgb, b0.a);
}
#elif PASS == 7 // ---------------- interface: the title's interface over a generated frame ----------------
// (crate::mvfg::interface) frameA the title's picture, frameB the same without its interface (crate::hudless): the
// generated frame was made from pictures without it, so where the two differ the interface is put back from the
// picture, unmoved, in proportion to the difference (its edges and translucent parts partly).
[numthreads(8, 8, 1)] void main(uint3 id : SV_DispatchThreadID)
{
    const int2 p = int2(id.xy);
    if (p.x >= int(osz.x) || p.y >= int(osz.y))
        return;
    const float4 shown = frameA.Load(int3(p, 0));
    const float3 bare = frameB.Load(int3(p, 0)).rgb;
    const float3 d = abs(shown.rgb - bare);
    float w = max(d.r, max(d.g, d.b));
    if ((flags & F_HDR) != 0u)
        w /= max(1.0, max(max(shown.r, max(shown.g, shown.b)), max(bare.r, max(bare.g, bare.b))));
    // (ViceForge v5) A gray translucent layer (panel, thin border, white text edge) is applied over the generated frame
    // the same way it sat over the real picture: dark layers scale down what is beneath, light layers lift toward white.
    // Pasting the real frame directly there froze a strip of road along faint panel borders at speed. Solid or strongly
    // colored interface elements are pasted as before.
    if (w * 255.0 <= 0.5)
        return;
    const float4 g = outImg[p];
    const float3 kd = (shown.rgb + 0.004) / (bare + 0.004);
    const float3 kl = (1.004 - min(shown.rgb, 1.0)) / (1.004 - min(bare, 1.0));
    const float kdl = min(kd.r, min(kd.g, kd.b));
    const float kdh = max(kd.r, max(kd.g, kd.b));
    const float kll = min(kl.r, min(kl.g, kl.b));
    const float klh = max(kl.r, max(kl.g, kl.b));
    float3 o = g.rgb + (shown.rgb - bare);
    float s = saturate((w * 255.0 - 24.0) / 24.0);
    if (kdh <= 1.02 && kdh - kdl < 0.08)
    {
        o = g.rgb * min(kd, 1.0);
        s = saturate((0.3 - kdl) * 10.0);
    }
    else if ((flags & F_HDR) == 0u && klh <= 1.02 && klh - kll < 0.08)
    {
        o = 1.0 - (1.0 - g.rgb) * min(kl, 1.0);
        s = saturate((0.3 - kll) * 10.0);
    }
    o = (flags & F_HDR) != 0u ? max(o, float3(0.0, 0.0, 0.0)) : saturate(o);
    outImg[p] = float4(lerp(o, shown.rgb, s), lerp(g.a, shown.a, s));
}
#endif
