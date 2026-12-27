#!/usr/bin/env python3
"""Translates the .metal shaders to WGSL for Windows, Linux and Intel Macs.

The picture has one source: .metal. The script rewrites it in Slang (almost the same language, only resource bindings
and entry points differ), and the slangc compiler produces WGSL. The result is in crates/gpu/wgsl and is kept in git,
so building the game does not need slangc: only those who change the shaders do.

    SLANGC=/path/to/slangc python3 tools/shaders.py
"""
import os, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "crates/gpu/wgsl"
SLANGC = os.environ.get("SLANGC", "slangc")

read = lambda p: (ROOT / p).read_text()
gfx = lambda n: read(f"crates/gfx/shaders/{n}.metal")
fx = lambda n: read(f"crates/fx/shaders/{n}.metal")

# Binding numbers: group 0 is resources, group 1 is samplers. Mirrors crates/gpu/src/portable/bind.rs.
BUFFER, TEXTURE, GRID, FRAGMENT, FETCH = 0, 16, 60, 64, 112

# Writing to a texture needs the format in the shader itself. Format substitution: portable/format.rs.
STORAGE = {
    "tile_detail:0": "rg32float", "tile_mount:0": "rg32float", "tile_grad:1": "rgba16float", "tile_noise:0": "rgba16float",
    "tile_ice:0": "rgba8unorm", "bake_puff:0": "rgba8unorm", "bake_light:1": "rgba8unorm", "bake_light:2": "rgba8unorm", "bake_curl:0": "rgba16float", "bake_noise:0": "rgba8unorm",
    "trail_clear:0": "rgba8unorm", "trail_stroke:0": "rgba8unorm",
}
GROUPS = {"uint": (64, 1, 1), "uint2": (8, 8, 1), "uint3": (4, 4, 4)}

SAMPLERS = ["s_rep", "s_two", "s_rep0", "s_cl", "s_cl0", "s_cmp", "s_near", "s_mip", "s_rep_mip"]
SAMPLER_NAMES = {"lin": "s_cl0", "rep": "s_rep_mip", "sm": "s_mip", "si": "s_mip"}

PRELUDE = """
#define mix lerp
#define smoothstep smooth_step
#define fract frac
#define dfdx ddx
#define dfdy ddy
#define discard_fragment() discard
#define distance_squared(a, b) dot((a) - (b), (a) - (b))
typedef float half; typedef float2 half2; typedef float3 half3; typedef float4 half4; typedef uint ushort; typedef float2x2 half2x2; typedef float3x3 half3x3;
// Metal matrix columns are stored in rows: M * v = mul(v, M).
float4 operator*(float4x4 m, float4 v) { return mul(v, m); }
float3 operator*(float3x3 m, float3 v) { return mul(v, m); }
float2 operator*(float2x2 m, float2 v) { return mul(v, m); }
// The edges may come in reverse order, and outside Metal the built-in function leaves that undefined.
__generic<int N> vector<float, N> smooth_step(vector<float, N> a, vector<float, N> b, vector<float, N> x) { let t = saturate((x - a) / (b - a)); return t * t * (3. - 2. * t); }
float smooth_step(float a, float b, float x) { float t = saturate((x - a) / (b - a)); return t * t * (3. - 2. * t); }
struct Gradient { float2 x, y; }; struct Level { float v; }; struct Bias { float v; };
Level level(float v) { Level l; l.v = v; return l; }
Bias bias(float v) { Bias l; l.v = v; return l; }
extension Texture2D<float4> {
    float4 sample(SamplerState s, float2 p) { return this.Sample(s, p); }
    float4 sample(SamplerState s, float2 p, Level l) { return this.SampleLevel(s, p, l.v); }
    float4 sample(SamplerState s, float2 p, Bias l) { return this.SampleBias(s, p, l.v); }
    float4 read(uint2 p) { return this.Load(int3(int2(p), 0)); }
    uint get_width() { uint w, h; this.GetDimensions(w, h); return w; }
    uint get_height() { uint w, h; this.GetDimensions(w, h); return h; }
}
extension WTexture2D<float2> {
    uint get_width() { uint w, h; this.GetDimensions(w, h); return w; }
    uint get_height() { uint w, h; this.GetDimensions(w, h); return h; }
}
extension WTexture2D<float4> {
    uint get_width() { uint w, h; this.GetDimensions(w, h); return w; }
    uint get_height() { uint w, h; this.GetDimensions(w, h); return h; }
}
extension Texture3D<float4> {
    float4 sample(SamplerState s, float3 p) { return this.SampleLevel(s, p, 0.); }
    float4 sample(SamplerState s, float3 p, Level l) { return this.SampleLevel(s, p, l.v); }
    float4 read(uint3 p) { return this.Load(int4(int3(p), 0)); }
    uint get_width() { uint w, h, d; this.GetDimensions(w, h, d); return w; }
    uint get_height() { uint w, h, d; this.GetDimensions(w, h, d); return h; }
    uint get_depth() { uint w, h, d; this.GetDimensions(w, h, d); return d; }
}
extension Texture2DArray<float4> {
    float4 sample(SamplerState s, float2 p, uint c) { return this.Sample(s, float3(p, float(c))); }
    float4 sample(SamplerState s, float2 p, uint c, Bias l) { return this.SampleBias(s, float3(p, float(c)), l.v); }
    float4 sample(SamplerState s, float2 p, uint c, Gradient g) { return this.SampleGrad(s, float3(p, float(c)), g.x, g.y); }
    float4 sample(SamplerState s, float2 p, uint c, Level l) { return this.SampleLevel(s, float3(p, float(c)), l.v); }
}
"""
# Outside Metal depth cannot be read with a linear filter, so ordinary samples use the nearest neighbour.
DEPTH = """
typealias ShadowMap = DepthTexture2DArray;
extension ShadowMap {
    float sample(SamplerState s, float2 p, uint c) { return this.SampleLevel(s_near, float3(p, float(c)), 0); }
    float sample_compare(SamplerComparisonState s, float2 p, uint c, float z) { return this.SampleCmpLevelZero(s, float3(p, float(c)), z); }
}
typealias DepthMap = DepthTexture2D;
extension DepthMap {
    float4 gather(SamplerState s, float2 p) { return this.Gather(s_near, p); }
    float read(uint2 p) { return this.Load(int3(int2(p), 0)); }
    uint get_width() { uint w, h; this.GetDimensions(w, h); return w; }
    uint get_height() { uint w, h; this.GetDimensions(w, h); return h; }
}
"""

COMMON = read("crates/gpu/shaders/common.metal")
# Only the Metal path has these entry points.
NATIVE = {"ui_fs"}
SCENE = "constant int BONES = %d, BEAR_BONES = %d;\n"


def bones():
    n = lambda f, k: int(re.search(rf"pub const {k}: usize = (\d+)", read(f)).group(1))
    return SCENE % (n("crates/core/src/rig.rs", "BONES"), n("crates/core/src/actors.rs", "BEAR_BONES"))


def libraries():
    scene = bones() + gfx("scene")
    libs = {f"{n}.metal": scene + gfx(n) for n in ["terrain", "mesh", "sky", "volume", "post", "bake"]}
    order = re.findall(r'include_str!\("\.\./shaders/(\w+)\.metal"\)', re.search(r"const SHADERS.*?;", read("crates/fx/src/lib.rs"), re.S).group(0))
    libs["fx"] = "\n".join(fx(n) for n in order)
    libs["ui.metal"] = read("crates/ui/shaders/ui.metal")
    libs["viewer"] = re.search(r'const SRC: &str = r#"(.*?)"#;', read("crates/gpu/src/viewer.rs"), re.S).group(1)
    return libs


def split_top(s, sep=","):
    out, depth, cur = [], 0, ""
    for ch in s:
        if ch in "([{<":
            depth += 1
        elif ch in ")]}>":
            depth -= 1
        if ch == sep and depth == 0:
            out.append(cur)
            cur = ""
        else:
            cur += ch
    return [x.strip() for x in out + [cur] if x.strip()]


def close(s, i, a="(", b=")"):
    depth = 0
    while True:
        depth += (s[i] == a) - (s[i] == b)
        if depth == 0:
            return i
        i += 1


def types(s):
    """Type names that are the same in bodies, structs and parameters."""
    s = re.sub(r"texture(2d|3d|2d_array)<\s*(?:float|half)\s*(?:,\s*access::(?:sample|read))?\s*>", lambda m: {"2d": "Texture2D<float4>", "3d": "Texture3D<float4>", "2d_array": "Texture2DArray<float4>"}[m.group(1)], s)
    s = s.replace("depth2d_array<float>", "ShadowMap").replace("depth2d<float>", "DepthMap")
    return s


VEC = {"packed_float3": "PF3", "packed_char4": "uint", "packed_uchar4": "uint", "uchar4": "uint", "packed_half2": "uint"}


def struct_fields(body):
    out = []
    for decl in split_top(re.sub(r"//[^\n]*", "", body), ";"):
        attr = re.findall(r"\[\[(.*?)\]\]", decl)
        d = re.sub(r"\s*\[\[.*?\]\]", "", decl)
        m = re.match(r"\s*([\w<>:, ]+?)\s+([\w\s,\[\]+*]+)$", d, re.S)
        ty, names = m.group(1).strip(), split_top(m.group(2))
        out += [(ty, n, attr) for n in names]
    return out


class Port:
    def __init__(self, name, src):
        self.name = name
        s = COMMON + src
        s = re.sub(r"/\*.*?\*/", "", s, flags=re.S)
        s = re.sub(r"//[^\n]*", "", s)
        s = re.sub(r"#include[^\n]*|using namespace metal;", "", s)
        s = re.sub(r"\bin\b", "in_v", s)
        s = re.sub(r"\bout\b", "out_v", s)
        s = re.sub(r"\binline\b ", "", s)
        s = re.sub(r"\bdevice const\b", "const device", s)
        # Two converters: one MSL quirk, one rule.
        self.consts = re.findall(r"constant bool (\w+) \[\[function_constant\((\d+)\)\]\];", s)
        s = re.sub(r"constant bool (\w+) \[\[function_constant\((\d+)\)\]\];", r"[vk::constant_id(\2)] const bool \1 = false;", s)
        s = re.sub(r"constexpr sampler \w+\(.*?\);", "", s)
        s = re.sub(r"(\w+)\.sample\(vol, ", r"sample_zero(\1, ", s)
        s = re.sub(r"\.(sample|gather)\((lin|rep|sm|si),", lambda m: f".{m[1]}({SAMPLER_NAMES[m[2]]},", s)
        # An expression of specialization constants hangs slangc, so it is pasted in as text.
        s = re.sub(r"constant bool (\w+) = ([^;]+);", r"\n#define \1 (\2)\n", s)
        s = re.sub(r"(?<=\n)constant (?=[\w ]+(?:\[\w*\])?\s*=)", "static const ", s)
        s = types(s)
        s = self.packed(s)
        s = s.replace("access::write", "W").replace("access::read_write", "RW")
        s = re.sub(r"(\d)\.h\b", r"\1.", s)
        s = self.resources(s)
        s, self.entries = self.cut_entries(s)
        s = self.structs(s)
        s = self.helpers(s)
        self.common = s

    def packed(self, s):
        """Bytes and halves: WGSL has no such types, the fields are stored as words."""
        s = re.sub(r"\b(\w+(?:\[\w+\])?\.normal)\[(\d)\]", r"s8(\1, \2)", s)
        s = re.sub(r"\b(\w+(?:\[\w+\])?\.(?:albedo|wind|params))\[(\d)\]", r"u8(\1, \2)", s)
        s = re.sub(r"float2\(half2\((\w+(?:\[\w+\])?\.uv)\)\)", r"unpack_half2(\1)", s)
        s = re.sub(r"\bskin\[([^\]]*)\]", r"u8x4(skin[\1])", s)
        s = re.sub(r"float4\(s\.(c0|c1)\)", r"float4(u8x4(s.\1))", s)
        s = re.sub(r"\buchar4\(", "u8x4(", s)
        s = re.sub(r"(?<!device )\buchar4 j\b", "uint4 j", s)
        return s.replace("uchar3(", "uint3(").replace("char3(", "int3(")

    def resources(self, s):
        """A struct made only of textures becomes a set of globals: the parameter and the argument disappear."""
        self.maps = {}
        for m in list(re.finditer(r"struct (\w+) \{([^}]*)\};", s)):
            f = struct_fields(m.group(2))
            if f and all(a and a[0].startswith("texture(") for _, _, a in f):
                self.maps[m.group(1)] = [(ty, n, int(re.search(r"\d+", a[0]).group())) for ty, n, a in f]
                s = s.replace(m.group(0), "")
        for name, f in self.maps.items():
            s = re.sub(rf"\({name} (\w+), ", "(", s)
            s = re.sub(rf"\(m, ", "(", s)
            s = re.sub(r"\bm\.(%s)\b" % "|".join(n for _, n, _ in f), lambda m: f"{name}_{m.group(1)}", s)
        return s

    def cut_entries(self, s):
        out, entries, last = "", [], 0
        for m in re.finditer(r"\b(vertex|fragment|kernel) (\w+) (\w+)\(", s):
            if m.start() < last:
                continue
            e = close(s, m.end() - 1)
            b = s.index("{", e)
            f = close(s, b, "{", "}")
            entries.append((m.group(1), m.group(2), m.group(3), s[m.end():e], s[b + 1:f], len(out)))
            out += s[last:m.start()]
            last = f + 1
        return out + s[last:], entries

    def structs(self, s):
        self.io = {}
        self.fetch = {}

        def fix(m):
            name, body = m.group(1), m.group(2)
            f = struct_fields(body)
            attrs = [a for _, _, at in f for a in at]
            io = any(re.match(r"position|color|flat|center", a) for a in attrs)
            if attrs and all(a.startswith("color(") for a in attrs) and name == "Geo":
                self.fetch[name] = [(ty, n, int(re.search(r"\d", a[0]).group())) for ty, n, a in f]
            lines, loc = [], 0
            for ty, n, at in f:
                sem, pre = "", ""
                if io and name not in self.fetch:
                    if "position" in at:
                        sem = " : SV_Position"
                    elif c := [a for a in at if a.startswith("color(")]:
                        sem = " : SV_Target" + re.search(r"\d", c[0]).group()
                        ty = {"float4": "float4", "half4": "float4"}.get(ty, ty)
                    else:
                        sem = f" : TEXCOORD{loc}"
                        loc += 1
                        if "flat" in at or ty in ("uint", "ushort"):
                            pre = "nointerpolation "
                        if any("no_perspective" in a for a in at):
                            pre = "noperspective "
                arr = ""
                if ty in VEC:
                    # Packed fields are stored as words and unpacked where they are read.
                    ty = VEC[ty]
                lines.append(f"    {pre}{ty} {n}{arr}{sem};")
            self.io[name] = io
            return f"struct {name} {{\n" + "\n".join(lines) + "\n};"

        return re.sub(r"struct (\w+) \{([^{}]*)\};", fix, s)

    def helpers(self, s):
        """References in the parameters of ordinary functions."""
        s = re.sub(r"\bconstant Shell &(\w+)(?=[,)])", r"Shell \1", s)
        s = re.sub(r"\bconstant (\w+) &(\w+)(?=[,)])", r"ConstantBuffer<\1> \2", s)
        s = re.sub(r"\bconst device atomic_uint \*(\w+)", r"StructuredBuffer<uint> \1", s)
        s = re.sub(r"\bdevice atomic_uint \*(\w+)", r"RWStructuredBuffer<Atomic<uint>> \1", s)
        s = re.sub(r"\bconst device (\w+) \*(\w+)", r"StructuredBuffer<\1> \2", s)
        s = re.sub(r"\bconstant (\w+) \*(\w+)", r"StructuredBuffer<\1> \2", s)
        s = re.sub(r"\bthread (\w+) &(\w+)", r"inout \1 \2", s)
        return self.body(s)

    def gradient(self, m):
        a, b = split_top(m.group(1))
        return f"Gradient gr; gr.x = {a}; gr.y = {b};"

    def body(self, s):
        s = re.sub(r"gradient2d gr\((.*?)\);", self.gradient, s)
        s = re.sub(r"atomic_load_explicit\(&(\w+\[.*?\]), memory_order_relaxed\)", r"\1", s)
        s = re.sub(r"atomic_fetch_add_explicit\(&(\w+)\[(.*?)\], (\w+), memory_order_relaxed\)", r"\1[\2].add(\3)", s)
        # A reference that is written through: the write goes straight to the buffer.
        for m in re.finditer(r"(?<!const )\bdevice (\w+) &(\w+) = ([^;]+);", s):
            s = s.replace(f" {m[2]} = p;", f" {m[3]} = p;")
        s = re.sub(r"\b(?:const device|constant|thread|device) (\w+) &(\w+) = ", r"\1 \2 = ", s)
        return s

    def entry(self, e):
        stage, ret, name, params, body, _ = e
        g, sig, pre = [], [], []
        base = FRAGMENT if stage == "fragment" else 0
        tex = lambda i: base + TEXTURE + i
        bind = lambda n: f"[[vk::binding({n}, 0)]] "
        frag_pos = "in_v.pos.xy"
        for p in split_top(params):
            attr = re.search(r"\[\[(.*?)\]\]", p)
            d = re.sub(r"\s*\[\[.*?\]\]", "", p).strip()
            a = attr.group(1) if attr else ""
            n = int(m.group()) if (m := re.search(r"\d+", a)) else 0
            ty, var = d.rsplit(" ", 1)
            if ty in self.maps:
                pass
            elif ty in self.fetch:
                for t, f, c in self.fetch[ty]:
                    g.append(bind(FETCH + c) + f"Texture2D<float4> fetch{c};")
                    pre.append(f"{ty} {var}; {var}.{f} = fetch{c}.Load(int3(int2(POS), 0)).r;")
            elif a == "vertex_id":
                sig.append(f"uint {var} : SV_VulkanVertexID")
            elif a == "instance_id":
                sig.append(f"uint {var} : SV_VulkanInstanceID")
            elif a == "front_facing":
                sig.append(f"bool {var} : SV_IsFrontFace")
            elif a == "stage_in":
                sig.append(f"{ty} {var}")
                frag_pos = f"{var}.pos.xy"
            elif a == "thread_position_in_grid":
                dims = {"uint": ".x", "uint2": ".xy", "uint3": ""}[ty]
                size = GROUPS[ty]
                sig.append("uint3 thread_id : SV_DispatchThreadID")
                g.append(bind(GRID) + "ConstantBuffer<uint4> grid_size;")
                pre.append(f"if (any(thread_id >= grid_size.xyz)) return; {ty} {var} = thread_id{dims};")
                ret_attr = f"[numthreads({size[0]}, {size[1]}, {size[2]})]\n"
            elif a == "threads_per_grid":
                pre.append(f"uint {var} = grid_size.x;")
            elif a.startswith("color("):
                g.append(bind(FETCH + n) + f"Texture2D<float4> fetch{n};")
                pre.append(f"{ty} {var} = fetch{n}.Load(int3(int2(POS), 0)){'.r' if ty == 'float' else ''};")
            elif a.startswith("texture("):
                if m := re.match(r"texture(2d|3d)<\w+, (W|RW)>", ty):
                    kind = "Texture" + m.group(1).upper()
                    f = STORAGE.get(f"{name}:{n}", "rgba16float")
                    ch = {"rg32float": "float2"}.get(f, "float4")
                    if m.group(2) == "RW":
                        # Outside Metal one texture cannot be read and written at once: a snapshot made by the engine is read.
                        g.append(bind(tex(n + 8)) + f"{kind}<float4> {var}_old;")
                        body = re.sub(rf"\b{var}\.read\(", f"{var}_old.read(", body)
                    f = f.replace("float", "f").replace("8unorm", "8")
                    g.append(bind(tex(n)) + f'[format("{f}")] W{kind}<{ch}> {var};')
                    body = self.writes(body, var, ch)
                else:
                    g.append(bind(tex(n)) + f"{ty} {var};")
            elif a.startswith("buffer("):
                b = bind(base + BUFFER + n)
                if m := re.match(r"constant (\w+) &(\w+)", d):
                    g.append(b + f"ConstantBuffer<{m.group(1)}> {m.group(2)};")
                elif m := re.match(r"(?:const device|constant) (\w+) \*(\w+)", d):
                    t = {"atomic_uint": "uint", "uchar4": "uint"}.get(m.group(1), m.group(1))
                    g.append(b + f"StructuredBuffer<{t}> {m.group(2)};")
                elif m := re.match(r"device (\w+) \*(\w+)", d):
                    t = {"atomic_uint": "Atomic<uint>"}.get(m.group(1), m.group(1))
                    g.append(b + f"RWStructuredBuffer<{t}> {m.group(2)};")
                else:
                    raise SystemExit(f"{name}: unknown buffer {p}")
            else:
                raise SystemExit(f"{name}: unknown parameter {p}")
        kind = {"vertex": "vertex", "fragment": "fragment", "kernel": "compute"}[stage]
        head = f'[shader("{kind}")]\n' + (ret_attr if stage == "kernel" else "")
        sem = " : SV_Target0" if stage == "fragment" and ret in ("float4", "half4") else ""
        pre = " ".join(pre).replace("POS", frag_pos)
        smp = "\n".join(f"[[vk::binding({i}, 1)]] {'SamplerComparisonState' if n == 's_cmp' else 'SamplerState'} {n};" for i, n in enumerate(SAMPLERS))
        maps = [bind(FRAGMENT + TEXTURE + i) + f"{t} {n}_{f};" for n, m in self.maps.items() for t, f, i in m]
        return "\n".join([PRELUDE, smp, DEPTH, read("tools/shaders.slang"), *maps, self.common, *g, f"{head}{ret} {name}({', '.join(sig)}){sem} {{ {pre}\n{self.body(body)}\n}}"])

    def writes(self, body, var, ch):
        while (i := body.find(f"{var}.write(")) >= 0:
            a = i + len(var) + 6
            e = close(body, a)
            v, at = split_top(body[a + 1:e])
            body = f"{body[:i]}{var}.Store({at}, {ch}({v}{'.xy' if ch == 'float2' else ''})){body[e + 1:]}"
        return body


def polish(s):
    """What slangc is right to write but naga does not accept."""
    # Depth maps take an integer mip number.
    s = re.sub(r"(fn \w+\( \w+ : texture_depth[^}]*textureSampleLevel[^;]*, )\(0\.0f\)\)\);", r"\1 0i));", s)
    # Compute shaders have no derivatives: the mip is always zero.
    if "@compute" in s:
        at = 0
        while (i := s.find("textureSample(", at)) >= 0:
            a = i + len("textureSample")
            e = close(s, a)
            s = f"{s[:i]}textureSampleLevel({s[a + 1:e]}, 0.0){s[e + 1:]}"
            at = a
    # A pointer to a uniform cannot be passed to a function, and naga does not translate a pointer to a struct field for Vulkan: pass a value.
    while m := re.search(r"fn (\w+)\(([^)]*?)(\w+) : ptr<(?:uniform, |function, (?=PF3_))(\w+)>", s):
        fn, before, var, ty = m.groups()
        k = before.count(" : ")
        e = s.index("\n}\n", m.end())
        body = s[m.end():e].replace(f"(*{var})", var)
        s = f"{s[:m.start()]}fn {fn}({before}{var} : {ty}{body}{s[e:]}"
        at = 0
        while (i := s.find(f"{fn}(", at)) >= 0:
            a = i + len(fn)
            at = a
            if s[:i].endswith("fn "):
                continue
            e = close(s, a)
            args = split_top(s[a + 1:e])
            args[k] = args[k].strip().removeprefix("&")
            s = f"{s[:a]}({', '.join(args)}{s[e:]}"
    return s


def run(job):
    lib, name, src, tmp = job
    f = Path(tmp) / f"{lib}.{name}.slang"
    f.write_text(src)
    o = OUT / f"{lib.removesuffix('.metal')}.{name}.wgsl"
    r = subprocess.run([SLANGC, str(f), "-entry", name, "-target", "wgsl", "-O2", "-line-directive-mode", "none", "-matrix-layout-row-major", "-o", str(o)], capture_output=True, text=True, timeout=60)
    err = "" if r.returncode == 0 else r.stderr + r.stdout
    if not err:
        o.write_text(polish(o.read_text()))
    return lib, name, o.name, err


def main():
    OUT.mkdir(exist_ok=True)
    keep = os.environ.get("SLANG_KEEP")
    tmp = keep or tempfile.mkdtemp()
    os.makedirs(tmp, exist_ok=True)
    jobs = []
    for lib, src in libraries().items():
        p = Port(lib, src)
        jobs += [(lib, e[2], p.entry(e), tmp) for e in p.entries if e[2] not in NATIVE and (not sys.argv[1:] or e[2] in sys.argv[1:])]
    with ThreadPoolExecutor(8) as ex:
        res = list(ex.map(run, jobs))
    bad = [r for r in res if r[3]]
    for lib, name, _, err in bad[:int(os.environ.get("ERRORS", 3))]:
        print(f"== {lib} {name}\n{err[:2500]}")
    print(f"done {len(res) - len(bad)}, with errors {len(bad)}")
    if bad:
        sys.exit(1)
    if not sys.argv[1:]:
        rows = "\n".join(f'    ("{l}", "{n}", include_str!("../../wgsl/{o}")),' for l, n, o, _ in res)
        (ROOT / "crates/gpu/src/portable/shaders.rs").write_text(f"//! Generated by tools/shaders.py: library, entry point, WGSL.\npub const SHADERS: &[(&str, &str, &str)] = &[\n{rows}\n];\n")


main()
