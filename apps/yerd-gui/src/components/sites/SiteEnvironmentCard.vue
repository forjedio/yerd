<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

import SiteNodePanel from "@/components/SiteNodePanel.vue";
import SegmentedControl from "@/components/ui/SegmentedControl.vue";
import Select from "@/components/ui/Select.vue";
import Switch from "@/components/ui/Switch.vue";
import { useToast } from "@/composables/useToast";
import { IpcError, wordpressAdminUsers } from "@/ipc/client";
import type { SiteEntry, StatusReport } from "@/ipc/types";
import { sitePhpChoices } from "@/lib/phpVersion";
import { frameworkDetail, frameworkLabel, httpsDetail, isAppSite, sourceDetail } from "@/lib/sites";

/**
 * The inspector's ENVIRONMENT card: PHP (not for Laravel Rust or Laravel Go sites, which
 * PHP doesn't serve) and Node versions, HTTPS, WordPress auto-login (WordPress
 * only), the detected framework and where the site comes from. Writes go up as events; the parent owns the mutations.
 */
const props = defineProps<{
  site: SiteEntry;
  report: StatusReport | null;
  phpVersions: string[];
  defaultPhp: string;
  home: string | null;
  /** The parked root serving this site, or null for a linked/unmatched one. */
  parentDir: string | null;
  busy?: boolean;
}>();

const emit = defineEmits<{
  changePhp: [site: SiteEntry, version: string];
  clearPhp: [site: SiteEntry];
  toggleSecure: [site: SiteEntry];
  changeWpAutoLogin: [site: SiteEntry, enabled: boolean, user: string | null];
  nodeChanged: [];
}>();

const { t } = useI18n();
const toast = useToast();

/** Above this many options the segmented control would overflow the row. */
const SEGMENTED_MAX = 6;

/** The PHP control's value for a site that follows the global default. */
const FOLLOW_DEFAULT = "default";

const phpOptions = computed(() => [
  { value: FOLLOW_DEFAULT, label: t("sites.environment.phpDefaultOption") },
  ...sitePhpChoices(props.site.php, props.phpVersions).map((version) => ({ value: version, label: version })),
]);

const phpSelectOptions = computed(() =>
  phpOptions.value.map((o) => (o.value === FOLLOW_DEFAULT ? o : { value: o.value, label: `PHP ${o.value}` })),
);

const phpValue = computed(() => (props.site.php_pinned ? props.site.php : FOLLOW_DEFAULT));

const phpSubtitle = computed(() => {
  if (!props.defaultPhp) return "";
  if (!props.site.php_pinned) return t("sites.environment.phpFollowsDefault", { version: props.defaultPhp });
  return props.site.php === props.defaultPhp
    ? t("sites.environment.phpSameAsDefault", { version: props.defaultPhp })
    : t("sites.environment.phpGlobalDefault", { version: props.defaultPhp });
});

const httpsSubtitle = computed(() => httpsDetail(props.site.secure, props.report?.ca.trusted_system));

/** Picking "Default" clears the pin; picking a version pins it, even the one
 *  an unpinned site already runs. */
function changePhp(version: string): void {
  if (version === FOLLOW_DEFAULT) {
    if (props.site.php_pinned) emit("clearPhp", props.site);
    return;
  }
  if (!props.site.php_pinned || version !== props.site.php) emit("changePhp", props.site, version);
}

type WpAdminUsersStatus = "idle" | "loading" | "ready" | "error";
const wpAdminUsersStatus = ref<WpAdminUsersStatus>("idle");
const wpAdminUsers = ref<{ value: string; label: string }[]>([]);
const wpAdminUsersOptions = computed(() => [
  { value: "", label: t("sites.environment.earliestAdmin") },
  ...wpAdminUsers.value,
]);

/** True while a "switch auto-login on" click is waiting on the admin list, so
 *  the switch can't be clicked again mid-check. */
const wpAutoLoginChecking = ref(false);

/** Bumped on every `loadWpAdminUsers` call so a response for a site the user
 *  has since navigated away from (closed the inspector, selected another site)
 *  can recognize it's stale and skip applying its result. */
let wpAdminUsersRequestId = 0;

/** Why the last admin-list fetch failed, shown inline under the switch. */
const wpAdminUsersError = ref<string | null>(null);

/** Fetch `name`'s admin list, reporting whether it is now loaded. A stale
 *  response (the user moved on) counts as a failure: it must not be acted on.
 *
 *  A failure never writes the saved auto-login setting: the lookup also runs
 *  when a site is merely selected, so it is reported (inline, plus a toast when
 *  `notify` is set for an explicit click) and the setting is left alone. */
async function loadWpAdminUsers(name: string, notify: boolean): Promise<boolean> {
  const requestId = ++wpAdminUsersRequestId;
  wpAdminUsersStatus.value = "loading";
  wpAdminUsersError.value = null;
  try {
    const users = await wordpressAdminUsers(name);
    if (requestId !== wpAdminUsersRequestId) return false;
    wpAdminUsers.value = users.map((u) => ({ value: u.login, label: u.display_name || u.login }));
    wpAdminUsersStatus.value = "ready";
    return true;
  } catch (e) {
    if (requestId !== wpAdminUsersRequestId) return false;
    wpAdminUsersStatus.value = "error";
    wpAdminUsersError.value = (e as IpcError).message || t("sites.environment.adminUsersFallback");
    if (notify) toast.error(t("sites.environment.adminUsersFailed"), wpAdminUsersError.value);
    return false;
  }
}

function retryWpAdminUsers(): void {
  void loadWpAdminUsers(props.site.name, true);
}

/** Switching auto-login on is gated on the admin list, retrying a fetch that
 *  failed earlier: the daemon needs a user to mint the token for, so the write
 *  only happens once the list is in hand. A failure toasts once and leaves the
 *  switch off, rather than writing "on" and immediately writing "off" again -
 *  which is three toasts for one click. Switching off needs no such check. */
async function toggleWpAutoLogin(site: SiteEntry, enabled: boolean): Promise<void> {
  const user = site.wp_auto_login_user || null;
  if (!enabled) {
    emit("changeWpAutoLogin", site, false, user);
    return;
  }
  wpAutoLoginChecking.value = true;
  try {
    if (wpAdminUsersStatus.value !== "ready" && !(await loadWpAdminUsers(site.name, true))) return;
  } finally {
    wpAutoLoginChecking.value = false;
  }
  if (props.site.name !== site.name) return;
  emit("changeWpAutoLogin", site, true, user);
}

function changeWpAutoLoginUser(site: SiteEntry, user: string): void {
  emit("changeWpAutoLogin", site, true, user || null);
}

/** Retargeting refetches the WordPress admin list for the site now in view, but
 *  only where auto-login is on: opening a site that isn't using it must not
 *  reach for the database (nor report that it couldn't). The request id is
 *  invalidated and the state cleared first, so a fetch left live across a
 *  switch can't report against the wrong site. */
watch(
  () => props.site.name,
  () => {
    wpAdminUsersRequestId += 1;
    wpAdminUsersStatus.value = "idle";
    wpAdminUsers.value = [];
    wpAdminUsersError.value = null;
    if (!props.site.is_wordpress || !props.site.wp_auto_login) return;
    void loadWpAdminUsers(props.site.name, false);
  },
  { immediate: true },
);

onUnmounted(() => {
  wpAdminUsersRequestId += 1;
});

const ROW = "flex min-h-14 items-center justify-between gap-4 px-4 py-2.5";
</script>

<template>
  <section>
    <h3 class="mb-2 px-1 text-[11px] font-semibold uppercase tracking-[0.6px] text-faint">
      {{ $t("sites.environment.heading") }}
    </h3>
    <div class="divide-y rounded-[10px] border bg-card" data-testid="environment-card">
      <div v-if="!isAppSite(site)" :class="ROW" data-testid="php-version-row">
        <div class="min-w-0">
          <p class="text-[13px] font-semibold">{{ $t("sites.environment.phpVersion") }}</p>
          <p class="truncate text-[11px] text-faint">{{ phpSubtitle }}</p>
        </div>
        <SegmentedControl
          v-if="phpOptions.length <= SEGMENTED_MAX"
          :model-value="phpValue"
          :options="phpOptions"
          :aria-label="$t('sites.environment.phpLabel')"
          manual-activation
          :disabled="busy"
          @update:model-value="changePhp"
        />
        <Select
          v-else
          :model-value="phpValue"
          :options="phpSelectOptions"
          :aria-label="$t('sites.environment.phpLabel')"
          :disabled="busy"
          @update:model-value="changePhp"
        />
      </div>

      <SiteNodePanel :site="site" @changed="emit('nodeChanged')" />

      <div :class="ROW">
        <div class="min-w-0">
          <p class="text-[13px] font-semibold">HTTPS</p>
          <p class="truncate text-[11px] text-faint" data-testid="https-subtitle">
            {{ httpsSubtitle }}
          </p>
        </div>
        <Switch
          :model-value="site.secure"
          :disabled="busy"
          aria-label="HTTPS"
          @update:model-value="emit('toggleSecure', site)"
        />
      </div>

      <div v-if="site.is_wordpress" class="px-4 py-2.5">
        <div class="flex min-h-9 items-center justify-between gap-4">
          <div class="min-w-0">
            <p class="text-[13px] font-semibold">{{ $t("sites.environment.wpAutoLogin") }}</p>
            <p class="text-[11px] text-faint">{{ $t("sites.environment.wpAutoLoginHint") }}</p>
          </div>
          <Switch
            :model-value="site.wp_auto_login ?? false"
            :disabled="busy || wpAutoLoginChecking"
            :aria-label="$t('sites.environment.wpAutoLoginLabel')"
            @update:model-value="toggleWpAutoLogin(site, $event)"
          />
        </div>
        <div
          v-if="site.wp_auto_login && wpAdminUsersStatus === 'ready'"
          class="mt-2 flex items-center justify-between gap-4"
        >
          <label class="text-xs text-muted-foreground" for="site-wp-admin-user">{{ $t("sites.environment.signInAs") }}</label>
          <Select
            id="site-wp-admin-user"
            :model-value="site.wp_auto_login_user ?? ''"
            :options="wpAdminUsersOptions"
            :disabled="busy"
            :aria-label="$t('sites.environment.signInAs')"
            @update:model-value="changeWpAutoLoginUser(site, $event)"
          />
        </div>
        <p
          v-else-if="site.wp_auto_login && wpAdminUsersStatus === 'error'"
          class="mt-2 flex items-center justify-between gap-4 text-xs text-destructive"
          role="alert"
          data-testid="wp-admin-users-error"
        >
          <span class="min-w-0 truncate" :title="wpAdminUsersError ?? undefined">
            {{ $t("sites.environment.adminUsersError", { error: wpAdminUsersError }) }}
          </span>
          <button
            type="button"
            class="shrink-0 font-medium text-brand hover:underline"
            @click="retryWpAdminUsers"
          >
            {{ $t("common.retry") }}
          </button>
        </p>
      </div>

      <div :class="ROW">
        <div class="min-w-0">
          <p class="text-[13px] font-semibold">{{ $t("sites.environment.framework") }}</p>
          <p class="truncate text-[11px] text-faint">{{ frameworkDetail(site) }}</p>
        </div>
        <span
          class="shrink-0 text-[13px] font-medium"
          :class="frameworkLabel(site) === 'Laravel' ? 'text-destructive' : 'text-foreground'"
          data-testid="framework-label"
        >
          {{ frameworkLabel(site) }}
        </span>
      </div>

      <div :class="ROW">
        <div class="min-w-0">
          <p class="text-[13px] font-semibold">{{ $t("sites.environment.source") }}</p>
          <p class="truncate text-[11px] text-faint">{{ sourceDetail(site, parentDir, home) }}</p>
        </div>
        <span
          class="shrink-0 rounded-md border bg-muted px-2 py-0.5 text-xs text-muted-foreground"
          data-testid="source-chip"
        >
          {{ site.kind === "linked" ? $t("sites.environment.linked") : $t("sites.environment.parked") }}
        </span>
      </div>
    </div>
  </section>
</template>
