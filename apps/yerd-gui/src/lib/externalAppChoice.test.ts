import { beforeEach, describe, expect, it, vi } from "vitest";

const openInTerminal = vi.fn();
vi.mock("@/ipc/client", () => ({
  openInTerminal: (...args: unknown[]) => openInTerminal(...args),
}));

const toastInfo = vi.fn();
const toastError = vi.fn();
vi.mock("@/composables/useToast", () => ({
  useToast: () => ({ success: vi.fn(), error: toastError, info: toastInfo }),
}));

import {
  notifyOutcome,
  openTerminalAt,
  optionsFor,
  resolveEditorLabel,
  selectedValue,
  type EditorLabel,
} from "./externalAppChoice";
import type { AppOption, PrefView } from "@/ipc/types";

const phpstorm: AppOption = { id: "phpstorm", label: "PhpStorm" };
const zed: AppOption = { id: "zed", label: "Zed" };
const detected = [phpstorm, zed];

function known(id: string, label: string, installed = true): PrefView {
  return { kind: "known", id, label, installed };
}

function custom(label: string, installed = true): PrefView {
  return { kind: "custom", id: null, label, installed };
}

const system: PrefView = { kind: "system", id: null, label: "", installed: true };

beforeEach(() => {
  openInTerminal.mockReset();
  toastInfo.mockReset();
  toastError.mockReset();
});

describe("resolveEditorLabel", () => {
  const cases: {
    name: string;
    override: PrefView | null;
    global: PrefView | null;
    detected: AppOption[];
    expected: EditorLabel;
  }[] = [
    {
      name: "honours an available per-site override over everything else",
      override: known("zed", "Zed"),
      global: known("phpstorm", "PhpStorm"),
      detected,
      expected: { system: false, label: "Zed" },
    },
    {
      name: "honours a per-site system override",
      override: system,
      global: known("phpstorm", "PhpStorm"),
      detected,
      expected: { system: true, label: "Open folder" },
    },
    {
      name: "falls through a missing override to an available global",
      override: known("sublime", "Sublime Text", false),
      global: known("zed", "Zed"),
      detected,
      expected: { system: false, label: "Zed" },
    },
    {
      name: "falls through a missing override and global to the best editor",
      override: custom("Nova", false),
      global: known("vscode", "VS Code", false),
      detected,
      expected: { system: false, label: "PhpStorm" },
    },
    {
      name: "uses an available custom editor",
      override: custom("Nova"),
      global: null,
      detected,
      expected: { system: false, label: "Nova" },
    },
    {
      name: "honours a global system preference",
      override: null,
      global: system,
      detected,
      expected: { system: true, label: "Open folder" },
    },
    {
      name: "auto-detects the best-ranked editor when nothing is stored",
      override: null,
      global: null,
      detected,
      expected: { system: false, label: "PhpStorm" },
    },
    {
      name: "falls back to the system default when nothing is detected",
      override: null,
      global: null,
      detected: [],
      expected: { system: true, label: "Open folder" },
    },
    {
      name: "falls through an unknown id to the system default",
      override: null,
      global: known("emacs", "emacs", false),
      detected: [],
      expected: { system: true, label: "Open folder" },
    },
  ];

  for (const c of cases) {
    it(c.name, () => {
      expect(resolveEditorLabel(c.override, c.global, c.detected)).toEqual(c.expected);
    });
  }
});

describe("optionsFor", () => {
  it("lists the unset entry, the detected editors and the system default", () => {
    expect(optionsFor("editor", null, detected, "Auto-detect")).toEqual([
      { value: "default", label: "Auto-detect" },
      { value: "phpstorm", label: "PhpStorm" },
      { value: "zed", label: "Zed" },
      { value: "system", label: "Open folder" },
    ]);
  });

  it("gives terminals a single System default entry", () => {
    const options = optionsFor("terminal", null, [{ id: "iterm2", label: "iTerm2" }], "unused");
    expect(options).toEqual([
      { value: "default", label: "System default" },
      { value: "iterm2", label: "iTerm2" },
    ]);
    expect(selectedValue("terminal", system)).toBe("default");
  });

  it("keeps an installed custom app selected", () => {
    const stored = custom("Nova");
    const options = optionsFor("editor", stored, detected, "Auto-detect");
    expect(options).toContainEqual({ value: "custom", label: "Nova" });
    expect(selectedValue("editor", stored)).toBe("custom");
  });

  it("marks a missing custom app as not installed and keeps it selected", () => {
    const stored = custom("Nova", false);
    const options = optionsFor("editor", stored, detected, "Auto-detect");
    expect(options).toContainEqual({ value: "custom", label: "Nova (not installed)" });
    expect(selectedValue("editor", stored)).toBe("custom");
  });

  it("marks a missing known app as not installed under its own id", () => {
    const stored = known("zed", "Zed", false);
    const options = optionsFor("editor", stored, detected, "Auto-detect");
    expect(options.filter((o) => o.value === "zed")).toEqual([
      { value: "zed", label: "Zed (not installed)" },
    ]);
    expect(selectedValue("editor", stored)).toBe("zed");
  });

  it("keeps an installed stored app the cached list does not have yet", () => {
    const stored = known("cursor", "Cursor");
    const options = optionsFor("editor", stored, detected, "Auto-detect");
    expect(options).toContainEqual({ value: "cursor", label: "Cursor" });
  });
});

describe("notifyOutcome", () => {
  it("stays quiet when nothing was missing", () => {
    notifyOutcome({ app: "Zed", missing: null });
    expect(toastInfo).not.toHaveBeenCalled();
  });

  it("names the missing app and what opened instead", () => {
    notifyOutcome({ app: "Zed", missing: "Nova" });
    notifyOutcome({ app: null, missing: "Ghostty" });
    expect(toastInfo.mock.calls).toEqual([
      ["Nova isn't installed, so Zed opened instead"],
      ["Ghostty isn't installed, so the system default opened instead"],
    ]);
  });
});

describe("openTerminalAt", () => {
  it("returns the outcome and toasts a fallback", async () => {
    openInTerminal.mockResolvedValue({ app: null, missing: "Ghostty" });
    await expect(openTerminalAt("/srv/blog", "failed")).resolves.toEqual({
      app: null,
      missing: "Ghostty",
    });
    expect(openInTerminal).toHaveBeenCalledWith("/srv/blog");
    expect(toastInfo).toHaveBeenCalledTimes(1);
  });

  it("toasts a failure and returns null", async () => {
    openInTerminal.mockRejectedValue(new Error("no terminal"));
    await expect(openTerminalAt("/srv/blog", "failed")).resolves.toBeNull();
    expect(toastError).toHaveBeenCalledWith("failed", "no terminal");
  });
});
