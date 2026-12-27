struct PF3 { float x, y, z; };
extension float3 { __implicit_conversion(100) __init(PF3 p) { this = float3(p.x, p.y, p.z); } }
extension PF3 { __implicit_conversion(100) __init(float3 v) { x = v.x; y = v.y; z = v.z; } }
uint u8(uint w, int i) { return (w >> (uint(i) * 8u)) & 255u; }
int s8(uint w, int i) { return int(w << (24u - uint(i) * 8u)) >> 24; }
uint4 u8x4(uint w) { return uint4(w & 255u, (w >> 8) & 255u, (w >> 16) & 255u, w >> 24); }
float2 unpack_half2(uint w) { return float2(f16tof32(w & 0xffffu), f16tof32(w >> 16)); }
// Nothing beyond the edge of the volume: Metal has an addressing mode for this, here it is a check.
float4 sample_zero(Texture3D<float4> t, float3 p) { return any(p < 0.) || any(p > 1.) ? float4(0.) : t.SampleLevel(s_cl0, p, 0.); }
