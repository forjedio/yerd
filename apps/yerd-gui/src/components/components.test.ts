import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import ComingSoon from "./ComingSoon.vue";
import SegmentedControl from "./ui/SegmentedControl.vue";
import Select from "./ui/Select.vue";
import StatusPill from "./StatusPill.vue";

describe("ComingSoon", () => {
  it("is non-interactive and explains why", () => {
    const w = mount(ComingSoon, {
      props: { reason: "needs a daemon Logs IPC" },
      slots: { default: "Logs" },
    });
    // aria-disabled + a hover explanation; no button/clickable element.
    expect(w.attributes("aria-disabled")).toBe("true");
    expect(w.attributes("title")).toContain("Logs IPC");
    expect(w.find("button").exists()).toBe(false);
    expect(w.text()).toContain("soon");
  });
});

describe("StatusPill tri-state tones", () => {
  it.each([
    ["ok", "bg-success"],
    ["bad", "bg-destructive"],
    ["unknown", "bg-muted-foreground"],
  ] as const)("tone %s uses the %s dot", (tone, klass) => {
    const w = mount(StatusPill, { props: { tone, label: tone } });
    expect(w.html()).toContain(klass);
    expect(w.text()).toContain(tone);
  });
});

describe("SegmentedControl", () => {
  const options = [
    { value: "8.3", label: "8.3" },
    { value: "8.4", label: "8.4" },
  ];

  it("renders each option and marks the selected one", () => {
    const w = mount(SegmentedControl, {
      props: { modelValue: "8.4", options, ariaLabel: "PHP version" },
    });
    const radios = w.findAll('[role="radio"]');
    expect(radios.map((r) => r.text())).toEqual(["8.3", "8.4"]);
    expect(radios[1]?.attributes("aria-checked")).toBe("true");
  });

  it("emits the clicked value", async () => {
    const w = mount(SegmentedControl, {
      props: { modelValue: "8.4", options, ariaLabel: "PHP version" },
    });
    await w.findAll('[role="radio"]')[0]?.trigger("click");
    expect(w.emitted("update:modelValue")).toEqual([["8.3"]]);
  });

  it("renders sans options at size md and mono by default", () => {
    const md = mount(SegmentedControl, {
      props: { modelValue: "8.4", options, ariaLabel: "PHP version", size: "md" },
    });
    const sm = mount(SegmentedControl, {
      props: { modelValue: "8.4", options, ariaLabel: "PHP version" },
    });
    expect(md.find('[role="radio"]').classes()).toContain("font-sans");
    expect(sm.find('[role="radio"]').classes()).toContain("font-mono");
  });

  it("renders an optional count with a warning tone when non-zero", () => {
    const w = mount(SegmentedControl, {
      props: {
        modelValue: "a",
        ariaLabel: "Tabs",
        options: [
          { value: "a", label: "A", count: 3 },
          { value: "b", label: "B", count: 2, countTone: "warning" as const },
          { value: "c", label: "C", count: 0, countTone: "warning" as const },
        ],
      },
    });
    const counts = w.findAll('[data-testid="segment-count"]');
    expect(counts.map((c) => c.text())).toEqual(["3", "2", "0"]);
    expect(counts[0]?.classes()).toContain("text-faint");
    expect(counts[1]?.classes()).toContain("text-warning");
    expect(counts[2]?.classes()).toContain("text-faint");
  });

  it("renders no count when the option has none", () => {
    const w = mount(SegmentedControl, {
      props: { modelValue: "8.4", options, ariaLabel: "PHP version" },
    });
    expect(w.find('[data-testid="segment-count"]').exists()).toBe(false);
  });

  it("emits nothing while disabled", async () => {
    const w = mount(SegmentedControl, {
      props: { modelValue: "8.4", options, ariaLabel: "PHP version", disabled: true },
    });
    await w.findAll('[role="radio"]')[0]?.trigger("click");
    expect(w.emitted("update:modelValue")).toBeUndefined();
  });
  it("emits nothing when the selected option is picked again", async () => {
    const w = mount(SegmentedControl, {
      props: { modelValue: "8.4", options, ariaLabel: "PHP version" },
    });
    await w.findAll('[role="radio"]')[1]?.trigger("click");
    expect(w.emitted("update:modelValue")).toBeUndefined();
  });

  it.each([
    [false, [["8.3"]]],
    [true, undefined],
  ])("with manualActivation %s, the click an arrow key causes emits %j", async (manualActivation, expected) => {
    const w = mount(SegmentedControl, {
      props: { modelValue: "8.4", options, ariaLabel: "PHP version", manualActivation },
    });
    const first = w.findAll('[role="radio"]')[0];
    await first?.trigger("keydown", { key: "ArrowLeft" });
    await first?.trigger("click");
    expect(w.emitted("update:modelValue")).toEqual(expected);
  });

  it("selects on Space or a pointer click once the arrow key is released", async () => {
    const w = mount(SegmentedControl, {
      props: { modelValue: "8.4", options, ariaLabel: "PHP version", manualActivation: true },
    });
    const first = w.findAll('[role="radio"]')[0];
    await first?.trigger("keydown", { key: "ArrowLeft" });
    await first?.trigger("keyup", { key: "ArrowLeft" });
    await first?.trigger("keydown", { key: " " });
    await first?.trigger("click");
    await w.setProps({ modelValue: "8.3" });
    const second = w.findAll('[role="radio"]')[1];
    await second?.trigger("keydown", { key: "ArrowRight" });
    await second?.trigger("pointerdown");
    await second?.trigger("click");
    expect(w.emitted("update:modelValue")).toEqual([["8.3"], ["8.4"]]);
  });
});

describe("Select", () => {
  it("lets a caller's classes replace the conflicting defaults", () => {
    const w = mount(Select, {
      props: {
        modelValue: "a",
        options: [{ value: "a", label: "A" }],
        class: "h-[34px] w-[200px]",
      },
    });
    const classes = w.find("select").classes();
    expect(classes).toEqual(expect.arrayContaining(["h-[34px]", "w-[200px]"]));
    expect(classes).not.toContain("h-8");
  });
});
