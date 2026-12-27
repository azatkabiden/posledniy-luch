"""The table of pipeline states for portable graphics: crates/gpu/src/portable/variants.rs.

Run from the root: python3 tools/variants.py path/to/luch
Goes through levels, screens and quality settings without a window and adds what the table does not have yet.
"""
import os
import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

OUT = "crates/gpu/src/portable/variants.rs"
HEAD = """//! The states the game draws with for each shader: pipelines are built from them on loading.
//! `tools/variants.py` puts the table together, `LUCH_VARIANTS=1 luch …` prints the missing rows.
use super::format::{MTLCompareFunction as C, MTLCullMode as M, MTLPrimitiveType as P};
use super::pipeline::{DepthStateObj, State};

const fn s(compare: C, write: bool, primitive: P, cull: M, ccw: bool, clamp: bool, bias: [u32; 3]) -> State {
    State { depth: DepthStateObj { compare, write }, primitive, cull, ccw, clamp, bias }
}
#[rustfmt::skip]
pub(super) const USED: &[(&str, State)] = &[
"""


def main():
    game = os.path.abspath(sys.argv[1])
    old = set(re.findall(r'^    \(".*\),$', open(OUT).read(), re.M))
    found = set()
    with tempfile.TemporaryDirectory() as tmp:
        shot = os.path.join(tmp, "a.png")
        runs = [["--bench", "2", "--level", l, "--quality", q] for l in ("summit", "glacier", "bear-forest", "avalanche", "pass", "sawmill", "village", "torchlight", "park", "free") for q in ("quiet", "balanced", "beautiful")]
        runs += [["--shot", shot, "--ui", u] for u in ("title", "hero", "levels", "ride", "pause", "settings", "camera", "controls", "photo", "finish")]
        for q in ("quiet", "balanced", "beautiful"):
            runs += [["--shot", shot, "--level", l, "--at", at, "--rider", r, "--quality", q] for l, at in (("glacier", "0.55"), ("bear-forest", "35s"), ("avalanche", "60s"), ("pass", "0.45"), ("sawmill", "0.5"), ("village", "0.9"), ("torchlight", "0.5"), ("park", "0.3")) for r in ("board", "ski")]
        def run(job):
            r = [os.path.join(tmp, f"{job[0]}.png") if i == shot else i for i in job[1]]
            return r, subprocess.run([game, *r], env={**os.environ, "LUCH_VARIANTS": "1"}, capture_output=True, text=True)

        for r, p in ThreadPoolExecutor(3).map(run, enumerate(runs)):
            if p.returncode:
                sys.exit(f"{r}: {p.stderr[-500:]}")
            for line in re.findall(r"(?:VARIANT|ВАРИАНТ) (.*)", p.stderr):
                name, compare, write, prim, cull, ccw, clamp, bias = line.split("|")
                found.add(f'    ("{name}", s(C::{compare}, {write}, P::{prim}, M::{cull}, {ccw}, {clamp}, {bias})),')
    print(f"{len(found - old)} new, {len(found | old)} in total")
    with open(OUT, "w") as f:
        f.write(HEAD + "\n".join(sorted(found | old)) + "\n];\n")


main()
