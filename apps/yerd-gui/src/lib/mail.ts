/**
 * Pure derivations for the Mail screen and the Mails window. No I/O; times
 * take `now` (epoch seconds) as an argument.
 */
import type { MailStatus, MailSummary } from "@/ipc/types";
import type { RemoteContentKind, RemoteContentRef } from "@/lib/mailLinks";
import { t } from "@/i18n";

const MONTHS = [
  "mail.time.jan",
  "mail.time.feb",
  "mail.time.mar",
  "mail.time.apr",
  "mail.time.may",
  "mail.time.jun",
  "mail.time.jul",
  "mail.time.aug",
  "mail.time.sep",
  "mail.time.oct",
  "mail.time.nov",
  "mail.time.dec",
] as const;
const WEEKDAYS = [
  "mail.time.sun",
  "mail.time.mon",
  "mail.time.tue",
  "mail.time.wed",
  "mail.time.thu",
  "mail.time.fri",
  "mail.time.sat",
] as const;
const DAY_MS = 86_400_000;

/** A sender split into its display name and address. */
export interface SenderParts {
  name: string;
  address: string;
}

/** Split `Name <addr>` (quotes stripped) or a bare address; a bare address has no name. */
export function senderParts(from: string): SenderParts {
  const named = from.match(/^\s*(.*?)\s*<([^>]+)>\s*$/);
  if (named) {
    return { name: (named[1] ?? "").replace(/^"|"$/g, "").trim(), address: (named[2] ?? "").trim() };
  }
  return { name: "", address: from.trim() };
}

/** The app a mail is grouped under: the sender's display name, else the
 *  attributed site, else the bare address. */
export function mailApp(m: MailSummary): string {
  const sender = senderParts(m.from);
  return sender.name || m.site || sender.address || t("mail.unknownSender");
}

/** One entry of the app filter menu. */
export interface AppOption {
  value: string;
  label: string;
  count: number;
}

/** The apps in the mailbox with their counts, sorted by name. An active filter
 *  whose mail is gone stays listed with a zero count. */
export function appOptions(list: readonly MailSummary[], selected: string): AppOption[] {
  const counts = new Map<string, number>();
  for (const m of list) {
    const app = mailApp(m);
    counts.set(app, (counts.get(app) ?? 0) + 1);
  }
  const options = [...counts.entries()]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([value, count]) => ({ value, label: value, count }));
  if (selected && !counts.has(selected)) options.push({ value: selected, label: selected, count: 0 });
  return options;
}

/** The mails of one app; `""` keeps them all. */
export function filterByApp(list: readonly MailSummary[], app: string): MailSummary[] {
  return app ? list.filter((m) => mailApp(m) === app) : [...list];
}

/** Mails explicitly marked unread (an older daemon omits `read`, counted as read). */
export function unreadCount(list: readonly MailSummary[]): number {
  return list.filter((m) => m.read === false).length;
}

function pad(n: number): string {
  return n < 10 ? `0${n}` : String(n);
}

function clock(d: Date): string {
  return `${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

function daysBefore(then: Date, now: Date): number {
  const a = new Date(then.getFullYear(), then.getMonth(), then.getDate()).getTime();
  const b = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  return Math.round((b - a) / DAY_MS);
}

function calendarDate(d: Date, kind: "year" | "older"): string {
  const month = MONTHS[d.getMonth()];
  return t(kind === "older" ? "mail.time.dayMonthYear" : "mail.time.dayMonth", {
    day: d.getDate(),
    month: month ? t(month) : "",
    year: d.getFullYear(),
  });
}

function weekday(d: Date): string {
  const day = WEEKDAYS[d.getDay()];
  return day ? t(day) : "";
}

type DayKind = "today" | "yesterday" | "week" | "year" | "older";

function dayKind(then: Date, now: Date): DayKind {
  const days = daysBefore(then, now);
  if (days === 0) return "today";
  if (days === 1) return "yesterday";
  if (days > 1 && days <= 6) return "week";
  return then.getFullYear() === now.getFullYear() ? "year" : "older";
}

/** A list row's time: `14:32`, `Yesterday`, `Mon`, `4 Nov` or `4 Nov 2025`; `-` without a date. */
export function listTime(epoch: number, now: number): string {
  if (!epoch) return "-";
  const then = new Date(epoch * 1000);
  const kind = dayKind(then, new Date(now * 1000));
  if (kind === "today") return clock(then);
  if (kind === "yesterday") return t("mail.time.yesterday");
  if (kind === "week") return weekday(then);
  return calendarDate(then, kind);
}

/** The reader's time: `Today 14:32`, `Yesterday 09:10`, `Mon 11:48`, `4 Nov 11:48`
 *  or `4 Nov 2025, 11:48`; `-` without a date. */
export function readerTime(epoch: number, now: number): string {
  if (!epoch) return "-";
  const then = new Date(epoch * 1000);
  const kind = dayKind(then, new Date(now * 1000));
  if (kind === "today") return t("mail.time.todayAt", { time: clock(then) });
  if (kind === "yesterday") return t("mail.time.yesterdayAt", { time: clock(then) });
  const date = kind === "week" ? weekday(then) : calendarDate(then, kind);
  return t(kind === "older" ? "mail.time.olderAt" : "mail.time.dateAt", { date, time: clock(then) });
}

/** The toolbar's capture pill. */
export interface CaptureState {
  tone: "ok" | "warn" | "off" | "pending";
  label: string;
  title: string;
}

/**
 * The capture pill from the daemon's mail status. The listener binds only at
 * startup, so after a toggle in the current daemon boot (`pendingRestart`) the
 * config and the listener disagree until Yerd restarts; that reads as
 * "Restart Yerd to apply" rather than a misleading "Port in use".
 */
export function captureStatus(mail: MailStatus | null, pendingRestart: boolean): CaptureState {
  if (!mail) return { tone: "off", label: t("mail.capture.unknown"), title: t("mail.capture.unknownTitle") };
  if (pendingRestart && mail.enabled !== mail.listening) {
    return {
      tone: "pending",
      label: t("mail.capture.pending"),
      title: mail.enabled ? t("mail.capture.pendingOnTitle") : t("mail.capture.pendingOffTitle"),
    };
  }
  const port = String(mail.port);
  if (mail.enabled && mail.listening) {
    return { tone: "ok", label: t("mail.capture.on", { port }), title: t("mail.capture.onTitle", { port }) };
  }
  if (mail.enabled) {
    return { tone: "warn", label: t("mail.capture.busy", { port }), title: t("mail.capture.busyTitle", { port }) };
  }
  return { tone: "off", label: t("mail.capture.off"), title: t("mail.capture.offTitle") };
}

/** Inputs for {@link laravelEnv}. */
export interface LaravelEnvInput {
  port: number;
  fromName: string;
  fromAddress: string;
}

function envQuoted(value: string): string {
  return value.replace(/\\/g, "\\\\").replace(/"/g, '\\"');
}

/** The Laravel `.env` lines that route an app's mail through Yerd's capture
 *  server. The From name defaults to Laravel's `${APP_NAME}` idiom; a typed
 *  backslash or double quote is escaped so the quoted value stays valid. */
export function laravelEnv({ port, fromName, fromAddress }: LaravelEnvInput): string {
  const name = envQuoted(fromName.trim()) || "${APP_NAME}";
  const address = envQuoted(fromAddress.trim()) || "hello@example.com";
  return [
    "MAIL_MAILER=smtp",
    "MAIL_HOST=127.0.0.1",
    `MAIL_PORT=${port}`,
    "MAIL_USERNAME=null",
    "MAIL_PASSWORD=null",
    "MAIL_ENCRYPTION=null",
    `MAIL_FROM_ADDRESS="${address}"`,
    `MAIL_FROM_NAME="${name}"`,
  ].join("\n");
}

/** The reader's remote-content bar text, or `null` when the mail has none. */
export function remoteSummary(refs: readonly RemoteContentRef[], loaded: boolean): string | null {
  if (refs.length === 0) return null;
  if (loaded) return t("mail.remote.loaded");
  const count = refs.length;
  if (refs.every((r) => r.kind !== "stylesheet")) return t("mail.remote.imagesBlocked", { count }, count);
  if (refs.every((r) => r.kind === "stylesheet")) return t("mail.remote.stylesheetsBlocked", { count }, count);
  return t("mail.remote.itemsBlocked", { count });
}

/** A remote reference's kind as shown in the Headers tab. */
export function remoteKindLabel(kind: RemoteContentKind): string {
  if (kind === "stylesheet") return t("mail.remote.kindStylesheet");
  if (kind === "css-url") return t("mail.remote.kindCssImage");
  return t("mail.remote.kindImage");
}

/** A short file-type label from a MIME type, e.g. `application/pdf` to `PDF`. */
export function mimeLabel(contentType: string): string {
  const sub = contentType.split("/")[1] ?? contentType;
  return sub.replace(/^x-/, "").toUpperCase();
}

/** `1 attachment` or `{n} attachments`. */
export function attachmentsLabel(n: number): string {
  return t("mail.attachments", { count: n }, n);
}

/** How the reader renders a message preview: following the host, or forced light or dark. */
export type MailPreviewScheme = "auto" | "light" | "dark";

/** A stored preview mode, falling back to `auto` for anything unrecognised. */
export function parseMailPreviewScheme(raw: string | null): MailPreviewScheme {
  return raw === "light" || raw === "dark" || raw === "auto" ? raw : "auto";
}

/** WCAG relative luminance below which a colour counts as dark: white and black text contrast equally there. */
const DARK_LUMINANCE = 0.179;
/** CIE L* at {@link DARK_LUMINANCE}: 116 * cbrt(0.179) - 16. */
const DARK_CIE_LIGHTNESS = 49.4;
/** OKLab L at {@link DARK_LUMINANCE} for a neutral colour: cbrt(0.179). */
const DARK_OK_LIGHTNESS = 0.564;

/** `color()` RGB spaces read with the sRGB transfer curve; close enough for a light or dark call. */
const RGB_SPACES = new Set(["srgb", "display-p3", "a98-rgb", "prophoto-rgb", "rec2020"]);
/** `color()` XYZ spaces, whose second channel is the luminance Y. */
const XYZ_SPACES = new Set(["xyz", "xyz-d50", "xyz-d65"]);

/** A colour component: `none` is 0, a percentage scales to `percentOf`. */
function colorComponent(raw: string | undefined, percentOf: number): number | null {
  if (raw === undefined) return null;
  if (raw.toLowerCase() === "none") return 0;
  const value = Number.parseFloat(raw);
  if (Number.isNaN(value)) return null;
  return raw.endsWith("%") ? (value / 100) * percentOf : value;
}

function linearize(channel: number): number {
  return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
}

function relativeLuminance(r: number, g: number, b: number): number {
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/**
 * Whether a computed colour is dark, or `null` when its format is not
 * recognised. WebKit reports a background in the syntax it was written in, so
 * this reads `rgb()` / `rgba()` and the `color()` RGB spaces by WCAG relative
 * luminance (below 0.179, where white and black text contrast equally), the
 * `color()` XYZ spaces by their Y channel at the same cut, and `oklab()` /
 * `oklch()` and `lab()` / `lch()` by lightness at the same cut (OK L below
 * 0.564, CIE L* below 49.4). Wide-gamut RGB channels (`display-p3`, `a98-rgb`,
 * `prophoto-rgb`, `rec2020`) are read as sRGB, which is close enough for a
 * light or dark call.
 */
export function isDarkColor(color: string): boolean | null {
  const match = /^([a-z-]+)\(\s*([^)]*)\)$/i.exec(color.trim());
  if (!match) return null;
  const fn = (match[1] ?? "").toLowerCase();
  const parts = (match[2] ?? "").split(/[\s,/]+/).filter((part) => part.length > 0);
  if (fn === "rgb" || fn === "rgba") {
    const channels = parts.slice(0, 3).map((part) => colorComponent(part, 255));
    if (channels.length < 3 || channels.some((c) => c === null)) return null;
    const [r, g, b] = channels.map((c) => linearize((c ?? 0) / 255));
    return relativeLuminance(r ?? 0, g ?? 0, b ?? 0) < DARK_LUMINANCE;
  }
  if (fn === "color") {
    const space = parts[0]?.toLowerCase() ?? "";
    const channels = parts.slice(1, 4).map((part) => colorComponent(part, 1));
    if (channels.length < 3 || channels.some((c) => c === null)) return null;
    if (XYZ_SPACES.has(space)) return (channels[1] ?? 0) < DARK_LUMINANCE;
    if (space !== "srgb-linear" && !RGB_SPACES.has(space)) return null;
    const [r, g, b] = channels.map((c) => (space === "srgb-linear" ? (c ?? 0) : linearize(c ?? 0)));
    return relativeLuminance(r ?? 0, g ?? 0, b ?? 0) < DARK_LUMINANCE;
  }
  if (fn === "oklab" || fn === "oklch") {
    const lightness = colorComponent(parts[0], 1);
    return lightness === null ? null : lightness < DARK_OK_LIGHTNESS;
  }
  if (fn === "lab" || fn === "lch") {
    const lightness = colorComponent(parts[0], 100);
    return lightness === null ? null : lightness < DARK_CIE_LIGHTNESS;
  }
  return null;
}
