"""Assert gallery PPM conformance for the preserved Phase 3A–3H captures."""
from pathlib import Path
import sys

WIDTH = 528

FRAMES = ("light", "repeat", "hover", "pressed", "after", "dark", "edges")
CHECKBOX_FRAMES = ("dark-checked", "checkbox-hover", "checkbox-pressed", "checked")
LAYOUT_FRAMES = ("layout-light", "layout-repeat", "layout-dark")
INPUT_FRAMES = ("input-empty", "input-focused", "input-edited", "input-repeat",
                "input-dark", "input-overflow")
CHOICE_FRAMES = ("choice-light", "choice-focus", "choice-pressed", "choice-dark", "choice-repeat")
SLIDER_FRAMES = ("slider-min", "slider-hover", "slider-drag", "slider-max", "slider-dark", "slider-repeat")
VISUAL_FRAMES = ("visual-empty", "visual-half", "visual-light", "visual-dark", "visual-repeat", "visual-focus")
TOLERANCE = 3


def load(folder, frame, height):
    capture = Path(folder) / f"{frame}.ppm"
    image = capture.read_bytes()
    header = f"P6\n{WIDTH} {height}\n255\n".encode()
    if not image.startswith(header) or len(image) != len(header) + WIDTH * height * 3:
        raise ValueError(f"Unexpected PPM header or size: {capture}")
    return image[len(header):]


def pixel(image, x, y):
    offset = (y * WIDTH + x) * 3
    return tuple(image[offset:offset + 3])


def main(cpu_folder, *vulkan_folders):
    # Detect the retained fixture by viewport size and validate its entire frame set.
    _, dimensions, *_ = (Path(cpu_folder) / "light.ppm").read_bytes().split(b"\n", 3)
    height = {b"528 488": 488, b"528 646": 646}[dimensions]
    frames = FRAMES if height == 488 else FRAMES + CHECKBOX_FRAMES
    has_layout = (Path(cpu_folder) / "layout-light.ppm").is_file()
    if has_layout:
        frames += LAYOUT_FRAMES
    has_input = (Path(cpu_folder) / "input-empty.ppm").is_file()
    if has_input:
        frames += INPUT_FRAMES
    has_choices = (Path(cpu_folder) / "choice-light.ppm").is_file()
    if has_choices:
        frames += CHOICE_FRAMES
    has_sliders = any(Path(cpu_folder).glob("slider-*.ppm"))
    has_visuals = any(Path(cpu_folder).glob("visual-*.ppm"))
    if any(Path(cpu_folder).glob("archive-*.ppm")):
        frames += ("archive-light","archive-narrow","archive-dark","archive-menu","archive-repeat","archive-dialog")
        for folder in (cpu_folder, *vulkan_folders):
            assert load(folder,"archive-menu",height)==load(folder,"archive-repeat",height)
    if has_sliders:
        frames += SLIDER_FRAMES
        if has_visuals:
            frames += VISUAL_FRAMES
        for folder in (cpu_folder, *vulkan_folders):
            assert {p.stem for p in Path(folder).glob("*.ppm")} == set(frames), folder
            if has_visuals:
                assert load(folder, "visual-dark", height) == load(folder, "visual-repeat", height)
            assert load(folder, "slider-dark", height) == load(folder, "slider-repeat", height)
    cpu = {frame: load(cpu_folder, frame, height) for frame in frames}
    if has_visuals:
        assert_visual_pixels(cpu)
    if has_sliders:
        assert_slider_pixels(cpu)
    assert cpu["light"] == cpu["repeat"]
    if has_layout:
        assert cpu["layout-light"] == cpu["layout-repeat"]
        assert_layout_pixels(cpu)
    if has_input:
        assert cpu["input-edited"] == cpu["input-repeat"]
        assert_input_pixels(cpu)
    if has_choices:
        assert cpu["choice-dark"] == cpu["choice-repeat"]
        assert_choice_pixels(cpu)
    primary = (67, 56, 202)
    white = (255, 255, 255)
    assert pixel(cpu["light"], 400, 200) == primary
    assert pixel(cpu["light"], 400, 240) == (244, 244, 245)
    assert pixel(cpu["light"], 400, 300) == white
    assert pixel(cpu["light"], 400, 350) == (225, 245, 234)
    assert pixel(cpu["light"], 400, 405) == (244, 244, 245)
    assert pixel(cpu["light"], 66, 178) == white  # Rounded corner leaves the card visible.
    assert pixel(cpu["after"], 120, 178) == (37, 99, 235)  # Keyboard focus ring.
    if height == 488:
        assert pixel(cpu["dark"], 120, 230) == (147, 197, 253)
    else:
        assert_checkbox_pixels(cpu)
    assert pixel(cpu["dark"], 400, 200) == (165, 180, 252)
    assert primary[0] < pixel(cpu["hover"], 400, 200)[0] < pixel(cpu["pressed"], 400, 200)[0]
    assert sum(pixel(cpu["light"], x, y) != white
               for y in range(63, 104) for x in range(66, 300)) > 600
    assert any(pixel(cpu["light"], x, y) != pixel(cpu["after"], x, y)
               for y in range(190, 209) for x in range(185, 218))
    assert pixel(cpu["edges"], 56, 70) == (20, 40, 60)
    assert pixel(cpu["edges"], 75, 70) == (37, 114, 126)
    print("CPU text, palette, local override, focus, interaction and edge samples passed")
    for lane in vulkan_folders:
        before = load(lane, "light", height)
        assert before == load(lane, "repeat", height), f"{lane}: unchanged capture differs"
        if has_layout:
            assert load(lane, "layout-light", height) == load(lane, "layout-repeat", height)
        if has_input:
            assert load(lane, "input-edited", height) == load(lane, "input-repeat", height)
        if has_choices:
            assert load(lane, "choice-dark", height) == load(lane, "choice-repeat", height)
        for frame, reference in cpu.items():
            actual = load(lane, frame, height)
            delta = max(abs(expected - rendered) for expected, rendered in zip(reference, actual))
            print(f"{lane} {frame}: max RGB delta={delta}")
            assert delta <= TOLERANCE, f"{lane}/{frame}: max RGB delta {delta} exceeds {TOLERANCE}"


def assert_visual_pixels(cpu):
    empty, half, light, dark, repeat, focus = (cpu[name] for name in VISUAL_FRAMES)
    accent = (157, 63, 37)
    border = (212, 212, 216)
    assert pixel(empty, 311, 250) == (244, 244, 245)
    assert pixel(half, 311, 250) == pixel(dark, 311, 250) == (255, 244, 200)
    assert pixel(half, 68, 195) == (251, 216, 191)  # Half-alpha corner.
    assert pixel(dark, 68, 195) == (136, 101, 77)
    assert pixel(half, 80, 409) == (244, 244, 245)
    assert pixel(light, 80, 409) == (248, 178, 127)  # Thumbnail replaces initials.
    assert pixel(half, 66, 543) == pixel(half, 69, 103) == (82, 82, 91)
    assert pixel(light, 78, 454) == border
    assert pixel(empty, 90, 509) == pixel(half, 400, 509) == border
    assert pixel(half, 90, 509) == pixel(light, 400, 509) == pixel(light, 292, 408) == accent
    assert pixel(dark, 400, 509) == pixel(dark, 292, 408) == (255, 185, 145)
    assert pixel(focus, 268, 104) != pixel(light, 268, 104)
    assert dark == repeat
    print("Card content, image alpha, avatar, status, theme focus and progress samples passed")


def assert_slider_pixels(cpu):
    primary = (67, 56, 202)
    assert pixel(cpu["slider-min"], 79, 304) == (255, 255, 255)
    assert pixel(cpu["slider-hover"], 79, 304) == (236, 235, 250)
    assert pixel(cpu["slider-drag"], 264, 304) == primary
    assert pixel(cpu["slider-drag"], 252, 304) == (37, 99, 235)
    assert pixel(cpu["slider-drag"], 312, 304) == (212, 212, 216)
    assert pixel(cpu["slider-max"], 312, 304) == primary
    assert pixel(cpu["slider-max"], 437, 304) == (37, 99, 235)
    assert pixel(cpu["slider-dark"], 419, 304) == (147, 197, 253)
    assert pixel(cpu["slider-dark"], 104, 382) == (250, 250, 250)
    assert pixel(cpu["slider-dark"], 311, 382) == (161, 161, 170)
    # The right-aligned value gains a digit at each step of this script.
    starts = [min(x for x in range(400, 462) for y in range(264, 288)
                  if pixel(cpu[name], x, y) == primary)
              for name in ("slider-min", "slider-drag", "slider-max")]
    assert starts[0] > starts[1] > starts[2]
    print("Slider endpoints, readout, hover, press, focus, local and disabled samples passed")


def assert_choice_pixels(cpu):
    assert pixel(cpu["choice-light"], 78, 447) == (67, 56, 202)  # Selected option.
    assert pixel(cpu["choice-light"], 78, 509) == (255, 255, 255)
    assert pixel(cpu["choice-focus"], 66, 447) != pixel(cpu["choice-light"], 66, 447)
    assert pixel(cpu["choice-pressed"], 78, 447) == (255, 255, 255)
    assert pixel(cpu["choice-pressed"], 78, 509) == (67, 56, 202)
    assert pixel(cpu["choice-pressed"], 302, 447) != pixel(cpu["choice-light"], 302, 447)
    assert pixel(cpu["choice-dark"], 78, 478) == (39, 39, 42)  # Disabled.
    assert pixel(cpu["choice-dark"], 78, 509) == (165, 180, 252)
    assert pixel(cpu["choice-dark"], 288, 447) == (165, 180, 252)  # On track.
    assert pixel(cpu["choice-dark"], 302, 447) == (24, 24, 60)  # On thumb.
    print("Radio exclusivity, keyboard ring, disabled option and switch state samples passed")


def assert_input_pixels(cpu):
    assert pixel(cpu["input-empty"], 130, 192) == (212, 212, 216)
    assert pixel(cpu["input-focused"], 130, 192) == (67, 56, 202)
    assert pixel(cpu["input-focused"], 74, 204) == (67, 56, 202)  # Static caret.
    assert pixel(cpu["input-edited"], 430, 212) == (244, 244, 245)  # Disabled field.
    assert any(pixel(cpu["input-empty"], x, y) != pixel(cpu["input-edited"], x, y)
               for y in range(206, 222) for x in range(78, 147))
    assert pixel(cpu["input-overflow"], 243, 212) == (165, 180, 252)  # End caret.
    assert pixel(cpu["input-overflow"], 261, 213) == (24, 24, 27)  # Clean inter-column gap.
    print("TextInput placeholder, local focus, disabled fill, editing and overflow samples passed")


def assert_layout_pixels(cpu):
    for frame, background, primary, ring, disabled in (
        ("layout-light", (255, 255, 255), (67, 56, 202), (255, 255, 255), (82, 82, 91)),
        ("layout-dark", (24, 24, 27), (165, 180, 252), (147, 197, 253), (161, 161, 170)),
    ):
        image = cpu[frame]
        assert pixel(image, 240, 340) == primary
        assert pixel(image, 263, 340) == background  # Gap between action buttons.
        assert pixel(image, 66, 240) == ring
        assert pixel(image, 284, 237) == disabled  # Checked control in the other column.
    print("Nested action gap, inherited themes and checkbox focus samples passed")


def assert_checkbox_pixels(cpu):
    assert pixel(cpu["light"], 69, 488) == (82, 82, 91)  # Unchecked outline.
    assert pixel(cpu["light"], 77, 484) == (255, 255, 255)
    assert pixel(cpu["checkbox-hover"], 77, 484) == (244, 244, 245)
    assert pixel(cpu["checkbox-pressed"], 77, 484) == (212, 212, 216)
    assert pixel(cpu["checked"], 77, 484) == (67, 56, 202)
    assert pixel(cpu["checked"], 77, 490) == (255, 255, 255)  # Checkmark ink.
    assert pixel(cpu["checked"], 66, 488) == (37, 99, 235)
    assert pixel(cpu["dark"], 66, 488) == (147, 197, 253)
    assert pixel(cpu["dark"], 77, 484) == (24, 24, 27)
    assert pixel(cpu["dark-checked"], 77, 484) == (165, 180, 252)
    assert pixel(cpu["dark-checked"], 77, 490) == (24, 24, 60)
    assert pixel(cpu["dark-checked"], 78, 525) == (16, 110, 76)  # Local accent.
    assert pixel(cpu["dark-checked"], 78, 567) == (161, 161, 170)  # Disabled checked.
    print("Checkbox unchecked, hover, press, focus, theme, ink and accent samples passed")


if __name__ == "__main__":
    main(*sys.argv[1:])
