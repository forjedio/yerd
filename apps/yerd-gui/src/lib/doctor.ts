import type { Diagnosis, ElevateTarget, Severity } from "@/ipc/types";
import { t } from "@/i18n";
import { type PrivilegeItem, privilegeStatus } from "@/lib/elevation";

/** Pure derivations for the Doctor screen. No I/O. */

/** A finding with its stable selection key. */
export interface FindingItem {
  key: string;
  finding: Diagnosis;
}

/** One list group: Problems (fail), Warnings (warn) or Info (ok). */
export interface FindingGroup {
  severity: Severity;
  label: string;
  items: FindingItem[];
}

const GROUP_ORDER: readonly Severity[] = ["fail", "warn", "ok"];

function groupLabel(severity: Severity): string {
  switch (severity) {
    case "fail":
      return t("doctor.groups.problems");
    case "warn":
      return t("doctor.groups.warnings");
    case "ok":
      return t("doctor.groups.info");
  }
}

/**
 * Groups the daemon's findings by severity, keeping daemon order within a group.
 * The synthetic `all_good` finding is dropped (the all-clear state replaces it)
 * and empty groups are left out. Keys are `code:title`, since codes repeat (one
 * `service_failed` per service); a repeated title gets a `#n` suffix.
 */
export function findingGroups(ds: readonly Diagnosis[]): FindingGroup[] {
  const seen = new Map<string, number>();
  const keyed = ds
    .filter((d) => d.code !== "all_good")
    .map((finding) => {
      const base = `${finding.code}:${finding.title}`;
      const n = seen.get(base) ?? 0;
      seen.set(base, n + 1);
      return { key: n === 0 ? base : `${base}#${n}`, finding };
    });
  return GROUP_ORDER.map((severity) => ({
    severity,
    label: groupLabel(severity),
    items: keyed.filter((i) => i.finding.severity === severity),
  })).filter((g) => g.items.length > 0);
}

/** The inspector chip for a finding's severity. */
export function severityChip(severity: Severity): string {
  switch (severity) {
    case "fail":
      return t("doctor.severity.fail");
    case "warn":
      return t("doctor.severity.warn");
    case "ok":
      return t("doctor.severity.ok");
  }
}

/** Whether any finding is a warning or failure, which is when Run safe fixes applies. */
export function hasActionable(ds: readonly Diagnosis[]): boolean {
  return ds.some((d) => d.severity === "warn" || d.severity === "fail");
}

/** The first problem or warning to select, or `null` so the all-clear state shows. */
export function defaultSelection(groups: readonly FindingGroup[]): string | null {
  const first = groups.find((g) => g.severity !== "ok");
  return first?.items[0]?.key ?? null;
}

/** The list and selection key of a system permission row. */
export function permissionKey(target: ElevateTarget): string {
  return `perm:${target}`;
}

/** Copy for a system permission's row and inspector. */
export interface PermissionCopy {
  /** Row subtitle, e.g. "Not trusted". */
  summary: string;
  /** Inspector chip, the summary up to any " - " explanation. */
  chip: string;
  description: string;
  cardTitle: string;
  cardBody: string;
}

function description(target: ElevateTarget, tld: string): string {
  switch (target) {
    case "trust":
      return t("doctor.permission.description.trust", { tld });
    case "resolver":
      return t("doctor.permission.description.resolver", { tld });
    case "ports":
      return t("doctor.permission.description.ports");
  }
}

function card(item: PrivilegeItem): { cardTitle: string; cardBody: string } {
  if (item.value === true) {
    return {
      cardTitle: t("doctor.permission.granted.title"),
      cardBody: item.unelevatable
        ? t("doctor.permission.granted.bodyManaged")
        : t("doctor.permission.granted.body"),
    };
  }
  if (item.value === null) {
    return {
      cardTitle: t("doctor.permission.unknown.title"),
      cardBody: t("doctor.permission.unknown.body"),
    };
  }
  if (!item.fixable) {
    return {
      cardTitle: t("doctor.permission.unavailable.title"),
      cardBody: t("doctor.permission.unavailable.body"),
    };
  }
  return {
    cardTitle: t("doctor.permission.needsPassword.title"),
    cardBody: t("doctor.permission.needsPassword.body"),
  };
}

/** The row subtitle, chip, description and status card for a system permission. */
export function permissionCopy(item: PrivilegeItem, tld: string): PermissionCopy {
  const status = privilegeStatus(item);
  const summary = status.charAt(0).toUpperCase() + status.slice(1);
  return {
    summary,
    chip: summary.split(" - ")[0] ?? summary,
    description: description(item.target, tld),
    ...card(item),
  };
}
