<script setup lang="ts">
import { useConfig } from "@/stores/config.ts";
import { Backend, Commands } from "@/backend";

import { computed, nextTick, onMounted, ref, TransitionGroup, watch } from "vue";
import { useI18n } from "vue-i18n";

import TitleBar from "@/components/TitleBar.vue";
import SettingsGroup from "@/components/ui/settings/SettingsGroup.vue";
import SettingsItem from "@/components/ui/settings/SettingsItem.vue";
import Switch from "@/components/ui/widgets/Switch.vue";
import SettingsPage from "@/components/ui/settings/SettingsPage.vue";
import { useTheme } from "@/composables/index.ts";

import "@/assets/scss/style.scss";
import HStack from "@/components/ui/view/HStack.vue";
import VStack from "@/components/ui/view/VStack.vue";
import SiteSettings from "./settings/SiteSettings.vue";
import SpeechSettings from "./settings/SpeechSettings.vue";
import NotificationSettings from "./settings/NotificationSettings.vue";
import OthersSettings from "./settings/OthersSettings.vue";
import UISettings from "./settings/UISettings.vue";
import CommentsSettings from "./settings/CommentsSettings.vue";
import APISettings from "./settings/APISettings.vue";
import { useDevMode } from "@/composables/config.ts";
import DevModeBadge from "@/components/ui/widgets/DevModeBadge.vue";
import { Utils } from "@/utils.ts";

const i18n = useI18n();

const { devMode } = useDevMode();

const tabs = computed(() => [
    { icon: "", translationKey: "speech" },
    { icon: "", translationKey: "comments", devModeOnly: true },
    { icon: "", translationKey: "site" },
    { icon: "", translationKey: "ui" },
    { icon: "", translationKey: "notification" },
    { icon: "", translationKey: "api", devModeOnly: true },
    { icon: "", translationKey: "others" },
].filter(t => !t.devModeOnly || devMode.value));

const { theme, isLight, isAccentTheme } = useTheme();

const inactiveTabClasses = computed(() => {
    const common = "rounded-lg px-3 py-2 transition duration-100 hover:scale-[1.02] active:scale-[1]".split(" ");
    
    if (isLight.value) {
        common.push("text-accent-600 hover:bg-accent-500 hover:bg-accent-alpha-30 active:bg-accent-600 active:bg-accent-alpha-60");
    } else {
        common.push("text-accent-200 hover:text-white hover:bg-accent-200 hover:bg-accent-alpha-20 active:text-white active:bg-accent-200 active:bg-accent-alpha-50");
    }

    return common.join(" ");
});

const activeTabClasses = computed(() => {
    const common = "rounded-lg px-3 py-2 text-accent-600 transition duration-100 hover:scale-[1.02] active:scale-[1] hover:text-white".split(" ");
    let useAccent = false;

    switch (theme.value) {
        case "leonida":
            common.push("bg-accent-600 text-white hover:bg-accent-600 active:bg-accent-600");
            break;
        default:
            useAccent = true;
            break;
    }

    if (useAccent && isAccentTheme.value) {
        if (isLight.value) {
            common.push("bg-accent-600 text-white hover:bg-accent-600 active:bg-accent-600");
        } else {
            common.push("bg-accent-400 text-white hover:bg-accent-400 active:bg-accent-400");
        }
    }
    return common.join(" ");
});

const tabKey = ref(tabs.value[0].translationKey);

// - MARK: Utilities + Setup

const maxWSize = "max-w-[1280px]";

const { loaded } = useConfig();

watch(() => i18n.locale.value, () => { 
    Backend.window.setTitle(i18n.t("general.settings"));
}, {
    immediate: true
});

onMounted(async () => {
    await loaded;
    Commands.selfWindowAppear();
});
</script>

<style lang="scss" scoped>
.tab-content-enter-from, .tab-content-leave-to {
    opacity: 0;
    order: 2;
}
.tab-content-enter-from {
    transform: translateY(30px);
}
.tab-content-leave-to {
    z-index: -10;
    filter: blur(5px);
    transform: scale(0.95);
}
.tab-content-enter-to, .tab-content-leave-from {
    opacity: 1;
    order: 1;
    transform: none;
}
.tab-content-move, .tab-content-enter-active, .tab-content-leave-active {
    transition-property: opacity, transform, filter;
    transition-duration: 0.5s;
    transition-timing-function: cubic-bezier(.06,.83,.42,.99);
}
.tab-content-leave-active {
    position: absolute;
    width: 100%;
}
</style>

<template>
    <!-- MARK: - Title bar -->
    <TitleBar>
        <template #left>
            <div data-tauri-drag-region class="absolute left-0 top-0 w-screen h-full">
                <div data-tauri-drag-region class="@container-[inline-size] flex flex-row h-full mx-auto" :class="maxWSize">
                    <div data-tauri-drag-region class="border-r-1 border-accent-500 w-[33cqi] h-full"></div>
                </div>
            </div>
        </template>
        
        <div class="shrink-0 font-black font-nunito">
            <div class="@container-[inline-size] flex flex-row w-screen mx-auto" :class="maxWSize">
                <div data-tauri-drag-region class="flex flex-row px-3 pb-2 items-stretch w-[33cqi] border-r-1 border-accent-500">
                    <div class="flex flex-row gap-2">
                        <h1 class="text-2xl px-3">{{ $t("general.settings") }}</h1>
                    </div>
                </div>

                <div data-tauri-drag-region class="grow flex flex-row px-3 pb-2">
                    <div class="flex flex-row gap-2">
                        <h1 class="text-2xl px-3">{{ $t(`settings.categories.${tabKey}`) }}</h1>
                    </div>
                </div>
            </div>
        </div>
    </TitleBar>

    <HStack grow class="shrink! @container-[inline-size] w-full basis-full min-h-0 min-w-0 mx-auto" :class="maxWSize">
        <!-- MARK: Tab sidebar -->
        <VStack class="h-full max-h-full overflow-x-hidden overflow-y-auto w-[33cqi] border-r-1 border-[#0002]">
            <VStack class="gap-1 p-3">
                <template v-for="tab in tabs" :key="tab.translationKey">
                    <div :class="tab.translationKey === tabKey ? activeTabClasses : inactiveTabClasses" @click="tabKey = tab.translationKey">
                        <HStack alignment="center" :spacing="2">
                            <span>{{ $t(`settings.categories.${tab.translationKey}`) }}</span>
                            <DevModeBadge v-if="tab.devModeOnly" />
                        </HStack>
                    </div>
                </template>
            </VStack>
        </VStack>

        <!-- MARK: Tab content -->
        <VStack grow class="shrink! relative h-full max-h-full overflow-clip">
            <TransitionGroup name="tab-content">
                <!-- MARK: Tab: Speech -->
                <SettingsPage v-if="tabKey === 'speech'" key="speech">
                    <SpeechSettings />
                </SettingsPage>
                
                <!-- MARK: Tab: Sites -->
                <KeepAlive key="site">
                    <SettingsPage v-if="tabKey === 'site'">
                        <SiteSettings />
                    </SettingsPage>
                </KeepAlive>

                <!-- MARK: Tab: Comments -->
                <SettingsPage v-if="tabKey === 'comments'" key="comments">
                    <CommentsSettings />
                </SettingsPage>
                
                <!-- MARK: Tab: UI -->
                <SettingsPage v-if="tabKey === 'ui'" key="ui">
                    <UISettings />
                </SettingsPage>

                <!-- MARK: Tab: Notifications -->
                <SettingsPage v-if="tabKey === 'notification'" key="notification">
                    <NotificationSettings />
                </SettingsPage>

                <!-- MARK: Tab: API -->
                <SettingsPage v-if="tabKey === 'api'" key="api">
                    <APISettings />
                </SettingsPage>

                <!-- MARK: Tab: Others -->
                <SettingsPage v-if="tabKey === 'others'" key="others">
                    <OthersSettings />
                </SettingsPage>
            </TransitionGroup>
        </VStack>
    </HStack>
</template>