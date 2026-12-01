import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";
import { defineComponent, h } from "vue";

import InsightsTimelineTrack from "./InsightsTimelineTrack.vue";
import { Tooltip, TooltipProvider } from "@/components/ui/tooltip";
import type { TimelineMarker, TrackSegment } from "@/lib/insights";

function render(marker: TimelineMarker | null, segments?: readonly TrackSegment[], label = "+1 → +2 ms · 1 ms", focusable = false) {
  const Host = defineComponent({
    setup: () => () =>
      h(TooltipProvider, null, () =>
        h(InsightsTimelineTrack, { marker, fill: "bg-warning", ring: "border-warning", label, segments, focusable }),
      ),
  });
  return mount(Host);
}

function markers(marker: TimelineMarker | null): (string | undefined)[] {
  return render(marker)
    .findAll("[data-marker]")
    .map((m) => m.attributes("data-marker"));
}

describe("InsightsTimelineTrack", () => {
  it.each([
    { label: "nothing without a marker", marker: null, want: [] },
    { label: "a hollow pip for an instant", marker: { kind: "instant", left: 0.3, right: 0.3 }, want: ["instant"] },
    { label: "a start pip for a point", marker: { kind: "point", left: 0.3, right: 0.302 }, want: ["start"] },
    { label: "a bar with both pips for a span", marker: { kind: "span", left: 0.1, right: 0.5 }, want: ["span", "start", "end"] },
  ] as const)("draws $label", ({ marker, want }) => {
    expect(markers(marker)).toEqual(want);
  });

  it.each([
    ["a focusable track with a label", true, "+1 ms", "0"],
    ["a plain track", false, "+1 ms", undefined],
    ["a focusable track without a label", true, "", undefined],
  ])("puts %s in the tab order only when it has a timing to show", (_name, focusable, label, tabindex) => {
    const span: TimelineMarker = { kind: "span", left: 0.1, right: 0.4 };
    expect(render(span, undefined, label, focusable).get('[data-testid="timeline-track"]').attributes("tabindex")).toBe(tabindex);
  });

  it("always draws the request line and places the span by percent", () => {
    const w = render({ kind: "span", left: 0.1, right: 0.5 });
    expect(w.get('[data-testid="timeline-track"]').attributes("aria-label")).toBe("+1 → +2 ms · 1 ms");
    const span = w.get('[data-marker="span"]').attributes("style");
    expect(span).toContain("left: 10%");
    expect(span).toContain("width: 40%");
    expect(w.get('[data-marker="end"]').attributes("style")).toContain("left: 50%");
  });

  it.each([
    { label: "no segments", segments: [], want: [] },
    {
      label: "one segment",
      segments: [{ left: 0, right: 0.25, fill: "bg-brand" }],
      want: [{ left: "left: 0%", width: "width: 25%" }],
    },
    {
      label: "contiguous segments",
      segments: [
        { left: 0, right: 0.2, fill: "bg-muted-foreground/50" },
        { left: 0.2, right: 0.5, fill: "bg-sky-500/70" },
        { left: 0.5, right: 1, fill: "bg-brand" },
      ],
      want: [
        { left: "left: 0%", width: "width: 20%" },
        { left: "left: 20%", width: "width: 30%" },
        { left: "left: 50%", width: "width: 50%" },
      ],
    },
  ])("draws phase segments: $label", ({ segments, want }) => {
    const phases = render(null, segments).findAll('[data-marker="phase"]');
    expect(phases).toHaveLength(want.length);
    phases.forEach((p, i) => {
      expect(p.attributes("style")).toContain(want[i]?.left);
      expect(p.attributes("style")).toContain(want[i]?.width);
      expect(p.classes()).toContain(segments[i]?.fill);
    });
  });

  it.each([
    { label: "segments only", segments: [{ left: 0, right: 1, fill: "bg-brand" }], disabled: false },
    { label: "neither marker nor segments", segments: [], disabled: true },
  ])("enables the tooltip for $label", ({ segments, disabled }) => {
    const w = render(null, segments, "Boot 24 ms → Middleware 8 ms");
    expect(w.get('[data-testid="timeline-track"]').attributes("aria-label")).toBe("Boot 24 ms → Middleware 8 ms");
    expect(w.findComponent(Tooltip).props("disabled")).toBe(disabled);
  });
});
