"""Exercise real X11 window events and capture Vulkan frames from the X display."""
import os
from pathlib import Path
import re
import subprocess
import sys
import time

binary, output = map(Path, sys.argv[1:])
fixture = Path("research/benchmarks/lutara-cpu-foundation/screenshots")
title = "^Lutara counter$"


def xdo(*args):
    return subprocess.check_output(["xdotool", *map(str, args)], text=True, timeout=5).strip()


def wait_for(child, check):
    deadline = time.monotonic() + 8
    while time.monotonic() < deadline:
        if child.poll() is not None:
            raise RuntimeError(f"window exited with {child.returncode}")
        if value := check():
            return value
        time.sleep(0.05)
    raise TimeoutError(f"window did not reach expected state: {check}")


def count(trace, entry):
    return sum(line.startswith(entry) for line in trace.read_text().splitlines())


def image(path, width, height):
    header = f"P6\n{width} {height}\n255\n".encode()
    data = path.read_bytes()
    if not data.startswith(header) or len(data) != len(header) + width * height * 3:
        raise RuntimeError(f"invalid capture size or header: {path}")
    return data[len(header):]


def capture(window, path, width, height):
    geo = dict(line.split("=", 1) for line in xdo("getwindowgeometry", "--shell", window).splitlines())
    assert (int(geo["WIDTH"]), int(geo["HEIGHT"])) == (width, height), geo
    origin = f'{os.environ["DISPLAY"]}+{geo["X"]},{geo["Y"]}'
    subprocess.run(["ffmpeg", "-v", "error", "-nostdin", "-n", "-f", "x11grab",
                    "-draw_mouse", "0", "-video_size", f"{width}x{height}", "-i", origin,
                    "-frames:v", "1", "-c:v", "ppm", "-pix_fmt", "rgb24", "-threads", "1", str(path)],
                   check=True, timeout=5)
    return image(path, width, height)


def match_cpu(actual, name):
    expected = image(fixture / f"{name}.ppm", 440, 280)
    error = max(abs(a - b) for a, b in zip(actual, expected, strict=True))
    print(f"{name} presented vs CPU: maximum RGB channel delta {error}", flush=True)
    assert error <= 3


def changed_counter(a, b):
    changed = 0
    for index in range(0, len(a), 3):
        if a[index:index+3] != b[index:index+3]:
            x, y = (index // 3) % 440, (index // 3) // 440
            assert 58 <= x < 180 and 161 <= y < 197, (x, y)
            changed += 1
    assert changed > 25
    print(f"changed counter pixels: {changed}", flush=True)


def window_id():
    result = subprocess.run(["xdotool", "search", "--onlyvisible", "--name", title],
                            text=True, capture_output=True, timeout=5)
    return result.stdout.strip()


def run_case(scale, exercise):
    trace = output / ("native-trace.txt" if scale == "1" else "dpi-trace.txt")
    runtime = output / "xdg-runtime"
    runtime.mkdir(mode=0o700, exist_ok=True)
    env = dict(os.environ, WINIT_X11_SCALE_FACTOR=scale, XDG_RUNTIME_DIR=str(runtime))
    with trace.open("xb") as log:
        child = subprocess.Popen([binary, "--trace"], env=env, stdout=log, stderr=log)
        try:
            window = wait_for(child, window_id)
            wait_for(child, lambda: count(trace, "frame "))
            assert re.search(r"adapter backend=Vulkan type=Cpu name=.*llvmpipe", trace.read_text())
            xdo("windowfocus", "--sync", window)
            frames = count(trace, "frame ")
            xdo("key", "Tab")
            wait_for(child, lambda: count(trace, "frame ") > frames)
            exercise(child, trace, window)
            xdo("key", "Escape")
            assert child.wait(timeout=5) == 0
            assert count(trace, "closed ") == 1
            assert "resources released window_state=true" in trace.read_text()
            assert not window_id(), "window still visible after graceful exit"
            print(f"scale={scale} graceful exit, window destroyed", flush=True)
        finally:
            if child.poll() is None:
                child.terminate()
                try:
                    child.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait()


def proc_usage(child):
    # Procfs comm can contain spaces, so split after the closing parenthesis.
    stat = Path(f"/proc/{child.pid}/stat").read_text().rsplit(")", 1)[1].split()
    return (int(stat[11]) + int(stat[12])) / os.sysconf("SC_CLK_TCK"), int(stat[21]) * os.sysconf("SC_PAGE_SIZE")


def scale_one(child, trace, window):
    before = capture(window, output / "before.ppm", 440, 280)
    match_cpu(before, "before")
    frames = count(trace, "frame ")
    xdo("mousemove", "--window", window, 65, 170, "click", 1)
    wait_for(child, lambda: count(trace, "frame ") > frames)
    assert count(trace, "activation ") == 1
    after = capture(window, output / "after.ppm", 440, 280)
    match_cpu(after, "after")
    changed_counter(before, after)

    frames = count(trace, "frame ")
    xdo("key", "Return")
    wait_for(child, lambda: count(trace, "frame ") > frames)
    assert count(trace, "activation ") == 2
    keyboard = capture(window, output / "keyboard.ppm", 440, 280)
    changed_counter(after, keyboard)

    xdo("windowsize", "--sync", window, 512, 320)
    wait_for(child, lambda: "size=512x320 scale=1" in trace.read_text())
    resized = capture(window, output / "resized.ppm", 512, 320)
    cropped = b"".join(resized[y*512*3:(y*512+440)*3] for y in range(280))
    assert cropped == keyboard

    frames = count(trace, "frame ")
    trace_offset = len(trace.read_text())
    # Expose a patch away from the pointer. Covering the entire surface can
    # trigger Occluded, which deliberately releases resources on suspension.
    subprocess.run(["xrefresh", "-geometry", "32x32+8+8"], check=True, timeout=5)
    wait_for(child, lambda: count(trace, "frame ") > frames)
    assert "resources repack=false upload_bytes=0 new_buffers=0" in trace.read_text()[trace_offset:]

    frames = count(trace, "frame ")
    subprocess.run(["xrefresh"], check=True, timeout=5)
    wait_for(child, lambda: count(trace, "frame ") > frames)
    assert capture(window, output / "restored.ppm", 512, 320) == resized

    cpu_before, _ = proc_usage(child)
    rss = []
    for count_before in range(2, 18):
        frames = count(trace, "frame ")
        xdo("key", "Return")
        wait_for(child, lambda: count(trace, "frame ") > frames)
        assert count(trace, "activation ") == count_before + 1
        rss.append(proc_usage(child)[1])
    cpu_after, _ = proc_usage(child)
    print(f"16 activations: app_cpu_s={cpu_after-cpu_before:.3f} sampled_app_rss_bytes={min(rss)}..{max(rss)}", flush=True)

    # Allow X11 map/resize/expose notifications to settle before taking the baseline.
    time.sleep(0.5)
    requests, submitted = count(trace, "request "), count(trace, "frame ")
    start = time.monotonic()
    cpu_before, rss_before = proc_usage(child)
    time.sleep(60)
    cpu_after, rss_after = proc_usage(child)
    print(f"quiet: app_cpu_s={cpu_after-cpu_before:.3f} endpoint_app_rss_bytes={rss_before}..{rss_after}", flush=True)
    request_delta = count(trace, "request ") - requests
    submit_delta = count(trace, "frame ") - submitted
    print(f"quiet {time.monotonic()-start:.3f}s: self_redraws={request_delta} submissions={submit_delta}", flush=True)
    assert request_delta == 0 and submit_delta == 0


def scale_one_and_half(child, trace, window):
    assert "size=660x420 scale=1.5" in trace.read_text()
    frames = count(trace, "frame ")
    xdo("mousemove", "--window", window, 98, 255, "click", 1)
    wait_for(child, lambda: count(trace, "frame ") > frames)
    assert count(trace, "activation ") == 1
    print("1.5× DPI: 660x420 surface and scaled pointer activation verified", flush=True)


run_case("1", scale_one)
run_case("1.5", scale_one_and_half)

# A process-local ICD override exercises the unsupported-adapter diagnostic.
runtime = output / "xdg-runtime"
result = subprocess.run([binary, "--trace"], text=True, capture_output=True, timeout=5,
                        env=dict(os.environ, XDG_RUNTIME_DIR=str(runtime),
                                 VK_DRIVER_FILES=str(output / "missing-icd.json")))
(output / "missing-adapter.txt").write_text(result.stderr)
assert result.returncode != 0 and any(
    detail in result.stderr for detail in ("create Vulkan surface", "no compatible Vulkan adapter")
), result.stderr
assert not window_id()
print("unsupported Vulkan adapter: actionable diagnostic and graceful failure", flush=True)
