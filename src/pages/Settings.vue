<script setup lang="ts">
import { makeConfigRef, makeDictRef } from "@/composables/config.ts";
import { ConfigModel, ConfigStore, SpeechDictionary, startImportFromOneComme, useConfig } from "@/stores/config.ts";
import { fromBackendToJs, fromJsToBackend } from "@/i18n/index.ts";
import { Backend } from "@/backend";

import { computed, ref, TransitionGroup, watch, WatchHandle, WatchSource } from "vue";
import { useI18n } from "vue-i18n";

import TitleBar from "@/components/TitleBar.vue";
import { AppSelect } from "@/components/ui/select/index.ts";
import Slider from "@/components/ui/widgets/Slider.vue";
import SettingsGroup from "@/components/ui/settings/SettingsGroup.vue";
import SettingsItem from "@/components/ui/settings/SettingsItem.vue";
import Switch from "@/components/ui/widgets/Switch.vue";
import SettingsPage from "@/components/ui/settings/SettingsPage.vue";
import { useAccentStyle, useTheme, useWindowStyling } from "@/composables/index.ts";
import SpeechDictionaryList from "@/components/SpeechDictionaryList.vue";

import "@/assets/scss/style.scss";
import HStack from "@/components/ui/view/HStack.vue";
import VStack from "@/components/ui/view/VStack.vue";
import ExperimentalBadge from "@/components/ui/widgets/ExperimentalBadge.vue";
import Badge from "@/components/ui/widgets/Badge.vue";
import { AppAlertDialog } from "@/components/ui/dialog";
import { PRODUCT_NAME } from "@/constants";
import { FontAwesome } from "@/components/ui/icons";
import MofuChatBrand from "@/components/ui/MofuChatBrand.vue";
import ContainerFrame from "@/components/ContainerFrame.vue";
import CollapsedPanel from "@/components/ui/CollapsedPanel.vue";

const i18n = useI18n();

const tabs = [
    { icon: "", translationKey: "speech" },
    // { icon: "", translationKey: "comments" },
    { icon: "", translationKey: "site" },
    { icon: "", translationKey: "ui" },
    // { icon: "", translationKey: "notification" },
    // { icon: "", translationKey: "api" },
    { icon: "", translationKey: "others" },
];

const { theme, isLight, isAccentTheme } = useTheme();

const inactiveTabClasses = computed(() => {
    const common = "rounded-lg px-3 py-2 transition duration-100 hover:scale-[1.02] active:scale-[1]".split(" ");
    
    if (isLight.value) {
        common.push("text-accent-600 hover:bg-accent-100 hover:bg-accent-alpha-80 active:bg-accent-200");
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

interface VisualStyle {
    id: string,
    platform: string[]
};


function isWindows11() {
    const version = Backend.os.version;
    const ver = version.split(".").map(c => parseInt(c));
    if (ver[0] < 10) return false;
    if (ver[1] > 0 || (ver[1] == 0 && ver[2] >= 22000)) return true;
    return false;
}

const visualStyles: VisualStyle[] = (() => {
    const { platform, version } = Backend.os;
    return [
        { id: "normal", platform: ["windows", "macos"] },
        { id: "acrylic", platform: ["windows"], requirement: () => parseInt(version.split(".")[0]) >= 10 },
        { id: "mica", platform: ["windows"], requirement: isWindows11 },
        { id: "vibrancy", platform: ["macos"] },
        { id: "glass", platform: ["macos"], requirement: () => Backend.type === "tauri" && parseInt(version.split(".")[0]) >= 26 },
    ].filter(c => c.platform.includes(platform) && (!c.requirement || c.requirement()));
})();

const tabIndex = ref(0);

const tabKey = computed(() => tabs[tabIndex.value].translationKey);

// - MARK: Config value refs

// MARK: Category: Speech
const voices = ref(speechSynthesis.getVoices());

const speechVoice = (() => {
    function defaultValue() {
        return voices.value.find(c => c.default);
    }

    return makeConfigRef({
        getFromConfig(c) {
            return c.config.speech.voice;
        },
        defaultValue() {
            return defaultValue();
        },
        deserialize(data) {
            return voices.value.find(c => c.name === data) ?? defaultValue();
        },
        serialize(data) {
            return data.name;
        },
    });
})();

// const speechVoice = ref(voices.value.filter(c => c.default)[0] ?? voices.value[0]);
const speechVolume = makeConfigRef({
    getFromConfig(c: ConfigModel) {
        return c.config.speech.volume;
    },
    defaultValue() {
        return 1;
    },
    debounce: true,
});

const speechRate = makeConfigRef({
    getFromConfig(c: ConfigModel) {
        return c.config.speech.rate;
    },
    defaultValue() {
        return 1;
    },
    debounce: true,
});

const speechPitch = makeConfigRef({
    getFromConfig(c: ConfigModel) {
        return c.config.speech.pitch;
    },
    defaultValue() {
        return 1;
    },
    debounce: true,
});

const speechFormat = makeConfigRef({
    getFromConfig(c: ConfigModel) {
        return c.config.speech.speechFormat;
    },
    defaultValue() {
        return "{comment}"
    },
    debounce: true,
});

const commentLengthLimit = makeConfigRef({
    getFromConfig(c) {
        return c.config.speech.commentLengthLimit;
    },
    defaultValue() {
        return true;
    },
});

const commentLength = makeConfigRef({
    getFromConfig(c) {
        return c.config.speech.commentLength;
    },
    defaultValue() {
        return 50;
    },
});

const nameLengthLimit = makeConfigRef({
    getFromConfig(c) {
        return c.config.speech.nameLengthLimit;
    },
    defaultValue() {
        return true;
    },
});

const nameLength = makeConfigRef({
    getFromConfig(c) {
        return c.config.speech.nameLength;
    },
    defaultValue() {
        return 10;
    },
});

const excludedUser = makeConfigRef({
    getFromConfig(c) {
        return c.config.speech.excludeUser;
    },
    defaultValue() {
        return "";
    },
});

const speechDict = makeDictRef({
    getFromConfig(container) {
        return container.dictionary;
    },
    defaultValue() {
        return [] as [from: string, to: string][];
    },
});

// MARK: Category: UI
// const darkMode = ref(false);

interface ThemeDefinition {
    id: string;
    criteria?: () => boolean;
}

const themes: ThemeDefinition[] = [
    { id: "accent" },
    { id: "leonida", criteria: () => true }
].filter(t => !t.criteria || (!!t.criteria && t.criteria()));

const themeConfig = makeConfigRef({
    getFromConfig(c) {
        return c.config.ui.theme;
    },
    defaultValue() {
        return themes[0];
    },
    deserialize(data) {
        return themes.find(t => t.id === data);
    },
    serialize(data) {
        return data.id;
    },
});

const darkMode = makeConfigRef({
    getFromConfig(c) {
        return c.config.ui.darkMode;
    },
    defaultValue() {
        return false;
    },
});

// const visualStyle = ref<VisualStyle>(visualStyles[0]);

const visualStyle = (() => {
    function defaultValue() {
        return visualStyles[0];
    }
    return makeConfigRef({
        getFromConfig(c) {
            return c.config.ui.windowStyle;
        },
        defaultValue() {
            return defaultValue();
        },
        serialize(data) {
            return data.id;
        },
        deserialize(data) {
            return visualStyles.find(c => c.id == data) ?? defaultValue();
        }
    });
})();

// MARK: Category: Others

const languageConfig = makeConfigRef({
    getFromConfig(c) {
        return c.config.app.lang;
    },
    defaultValue() {
        return "?";
    }
});

// - MARK: Utilities + Setup

const initialized = ref(false);

const maxWSize = "max-w-[1280px]";

const { defaultBackground } = useWindowStyling();

const colors = [
    { hue: 340, saturation: 27 },
    { hue: 0, saturation: 30 },
    { hue: 12, saturation: 40 },
    { hue: 46, saturation: 17 },
    { hue: 84, saturation: 13 },
    { hue: 168, saturation: 17 },
    { hue: 226, saturation: 21 },
    { hue: 272, saturation: 25 },
];

const accentProfile = makeConfigRef({
    getFromConfig(c) {
        return c.config.ui.accentProfile;
    },
    defaultValue() {
        return { hue: 340, saturation: 27 };
    },
});

// const accentProfile = ref({ hue: 340, saturation: 27 });

function applyAccent(color: { hue: number, saturation: number }) {
    accentProfile.value = color;
}

speechSynthesis.addEventListener("voiceschanged", _ => {
    voices.value = speechSynthesis.getVoices();

    const def = voices.value.find(c => c.default)!;

    const config = ConfigStore.config(c => c.config.speech);
    if (!config) return;

    speechVoice.value = voices.value.find(c => c.name === config.voice) ?? def;
});

const { accentStyle } = useAccentStyle();

function watchDict<S>(watcher: WatchSource<S>, cb: (data: SpeechDictionary, value: S) => void): WatchHandle {
    return watch(watcher, async value => { 
        if (!initialized.value) return;

        const data = ConfigStore.dict(d => d);
        if (!data) return;

        cb(data, value);
        await ConfigStore.saveConfig();
    }, {
        deep: true
    });
}

watchDict(() => speechDict.value, async (data, value) => {
    data.dictionary = value;
});

useConfig();

watch(() => i18n.locale.value, () => { 
    Backend.window.setTitle(i18n.t("general.settings"));
}, {
    immediate: true
});

const landingImportDialogOpen = ref(false);
const landingImportInProgressDialogOpen = ref(false);
const landingStep2DialogOpen = ref(false);

async function importFromOneComme() {
    let services = ConfigStore.config(c => c.services);
    if (!services) return;

    landingImportInProgressDialogOpen.value = true;

    await startImportFromOneComme();

    landingImportInProgressDialogOpen.value = false;
    landingStep2DialogOpen.value = true;
}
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
    <ContainerFrame>
        <TitleBar>
            <template #left>
                <div data-tauri-drag-region class="absolute left-0 top-0 w-screen h-full">
                    <div data-tauri-drag-region class="@container-[inline-size] flex flex-row h-full mx-auto" :class="maxWSize">
                        <div data-tauri-drag-region class="border-r-1 border-accent-500 w-[33cqi] h-full"></div>
                    </div>
                </div>
            </template>
            
            <div class="shrink-0 font-black">
                <div class="@container-[inline-size] flex flex-row w-screen mx-auto" :class="maxWSize">
                    <div data-tauri-drag-region class="flex flex-row px-3 pb-2 items-stretch w-[33cqi] border-r-1 border-accent-500">
                        <div class="flex flex-row gap-2">
                            <h1 class="text-2xl px-3">{{ $t("general.settings") }}</h1>
                        </div>
                    </div>

                    <div data-tauri-drag-region class="grow flex flex-row px-3 pb-2">
                        <div class="flex flex-row gap-2">
                            <h1 class="text-2xl px-3">{{ $t(`settings.categories.${tabs[tabIndex].translationKey}`) }}</h1>
                        </div>
                    </div>
                </div>
            </div>
        </TitleBar>

        <HStack grow class="shrink! @container-[inline-size] w-full basis-full min-h-0 min-w-0 mx-auto" :class="maxWSize">
            <!-- MARK: Tab sidebar -->
            <VStack class="h-full max-h-full overflow-x-hidden overflow-y-auto w-[33cqi] border-r-1 border-[#0002]">
                <VStack class="gap-1 p-3">
                    <template v-for="(tab, index) in tabs" :key="index">
                        <div :class="index == tabIndex ? activeTabClasses : inactiveTabClasses" @click="tabIndex = index">
                            {{ $t(`settings.categories.${tabs[index].translationKey}`) }}
                        </div>
                    </template>
                </VStack>
            </VStack>

            <!-- MARK: Tab content -->
            <VStack grow class="shrink! relative h-full max-h-full overflow-x-hidden overflow-y-auto">
                <TransitionGroup name="tab-content">
                    <!-- MARK: Tab: Speech -->
                    <SettingsPage v-if="tabKey === 'speech'" key="speech">
                        <SettingsGroup>
                            <SettingsItem :label="$t('settings.speech.voice')">
                                <AppSelect.Root v-model="speechVoice" :mandatory="true" :multiple="false">
                                    <AppSelect.Activator class="mr-5 min-w-0">
                                        <AppSelect.Value v-slot="{ selectedValue }">
                                            {{ `(${(selectedValue as SpeechSynthesisVoice)?.lang}) ${(selectedValue as SpeechSynthesisVoice)?.name}` }}
                                        </AppSelect.Value>
                                        <AppSelect.Placeholder />
                                        <AppSelect.Cue />
                                    </AppSelect.Activator>

                                    <AppSelect.Content>
                                        <AppSelect.Item v-for="voice in voices" :key="voice.voiceURI" :value="voice">
                                            {{ `(${voice.lang}) ${voice.name}` }}
                                        </AppSelect.Item>
                                    </AppSelect.Content>
                                </AppSelect.Root>
                            </SettingsItem>
                        </SettingsGroup>

                        <SettingsGroup>
                            <SettingsItem :label="$t('settings.speech.volume')">
                                <Slider :min="0" :max="1" :step="0.01" v-model="speechVolume" class="mr-5 w-full" />
                            </SettingsItem>
                            <SettingsItem :label="$t('settings.speech.rate')">
                                <Slider :min="0" :max="10" :step="0.1" v-model="speechRate" class="mr-5 w-full" />
                            </SettingsItem>
                            <SettingsItem :label="$t('settings.speech.pitch')">
                                <Slider :min="0" :max="2" :step="0.1" v-model="speechPitch" class="mr-5 w-full" />
                            </SettingsItem>
                        </SettingsGroup>

                        <SettingsGroup>
                            <SettingsItem :label="$t('settings.speech.commentLengthLimit')">
                                <VStack v-if="commentLengthLimit">
                                    <input class="text-sm bg-accent-input-bg rounded-md outline-none border border-accent-input-border px-3 py-1 text-accent-input-text" type="number" :min="0" :max="50" v-model="commentLength" />
                                </VStack>
                                <Switch v-model="commentLengthLimit" class="mx-5" />
                            </SettingsItem>
                            <SettingsItem :label="$t('settings.speech.nameLengthLimit')">
                                <VStack v-if="nameLengthLimit">
                                    <input class="text-sm bg-accent-input-bg rounded-md outline-none border border-accent-input-border px-3 py-1 text-accent-input-text" type="number" :min="0" :max="50" v-model="nameLength" />
                                </VStack>
                                <Switch v-model="nameLengthLimit" class="mx-5" />
                            </SettingsItem>
                        </SettingsGroup>

                        <SettingsGroup :label="$t('settings.speech.excludedUser')">
                            <textarea class="font-mono bg-white px-5 py-3 outline-none" v-model="excludedUser"></textarea>
                        </SettingsGroup>

                        <SettingsGroup>
                            <SettingsItem :label="$t('settings.speech.speechFormat')">
                                <VStack grow class="h-full w-full pr-5">
                                    <input class="text-sm bg-accent-input-bg rounded-md outline-none border border-accent-input-border px-3 py-1 text-accent-input-text" v-model="speechFormat" />
                                </VStack>
                            </SettingsItem>
                            <template #footer>
                                <code class="select-text bg-accent-subtle-bg-3 text-accent-700 dark:text-white px-1 py-0.5 rounded-md">{comment}</code> = 留言 | 
                                <code class="select-text bg-accent-subtle-bg-3 text-accent-700 dark:text-white px-1 py-0.5 rounded-md">{name}</code> = 名稱 | 
                                <code class="select-text bg-accent-subtle-bg-3 text-accent-700 dark:text-white px-1 py-0.5 rounded-md">{nickname}</code> = 暱稱 or 名稱
                            </template>
                        </SettingsGroup>

                        <SettingsGroup :label="$t('settings.speech.speechReplacement')">
                            <SpeechDictionaryList :entries="speechDict" />
                        </SettingsGroup>
                    </SettingsPage>
                    
                    <!-- MARK: Tab: Sites -->
                    <SettingsPage v-if="tabKey === 'site'" key="site">
                        <CollapsedPanel label="Twitch" class="my-0">
                            <VStack class="gap-5 p-3">
                                <SettingsGroup>
                                    <SettingsItem label="接收忠誠點數訊息">
                                        <Switch class="mr-5" />
                                    </SettingsItem>
                                </SettingsGroup>
                                <SettingsGroup>
                                    <SettingsItem label="顯示忠誠點數訊息">
                                        <Switch class="mr-5" />
                                    </SettingsItem>
                                </SettingsGroup>

                                <SettingsGroup>
                                    <SettingsItem label="標示共享聊天室非本台留言">
                                        <Switch class="mr-5" />
                                    </SettingsItem>
                                    <SettingsItem label="朗讀共享聊天室非本台留言">
                                        <Switch class="mr-5" />
                                    </SettingsItem>
                                </SettingsGroup>
                            </VStack>
                        </CollapsedPanel>
                        
                        <CollapsedPanel label="YouTube" class="my-0">
                            <VStack class="gap-5 p-3">
                                <SettingsGroup>
                                    <SettingsItem label="從帳號代碼中刪除開頭的 @">
                                        <Switch class="mr-5" />
                                    </SettingsItem>
                                </SettingsGroup>
                            </VStack>
                        </CollapsedPanel>
                    </SettingsPage>

                    <!-- MARK: Tab: Comments -->
                    <SettingsPage v-if="tabKey === 'comments'" key="comments">
                        <SettingsGroup>
                            <SettingsItem label="記錄時使用暱稱">
                                <Switch />
                            </SettingsItem>
                            <SettingsItem label="將指定字元開頭的留言註冊為暱稱">
                                <Switch />
                            </SettingsItem>
                            <SettingsItem label="輸出免費禮物">
                                <Switch />
                            </SettingsItem>
                            <SettingsItem label="替換使用者頭像">
                                <Switch />
                            </SettingsItem>
                            <SettingsItem label="在應用程式中顯示使用者頭像">
                                <Switch :disabled="true" />
                            </SettingsItem>
                        </SettingsGroup>
                    </SettingsPage>
                    
                    <!-- MARK: Tab: UI -->
                    <SettingsPage v-if="tabKey === 'ui'" key="ui">
                        <SettingsGroup :label="$t('settings.ui.settingGroups.theme.heading')" :footer="$t('settings.ui.settingGroups.theme.footer')">
                            <SettingsItem :label="$t('settings.ui.mofuTheme')">
                                <AppSelect.Root v-model="themeConfig" :mandatory="true" :multiple="false">
                                    <AppSelect.Activator class="mr-5 min-w-0">
                                        <AppSelect.Value v-slot="{ selectedValue }">
                                            <HStack alignment="center" :spacing="1">
                                                {{ $t(`settings.ui.mofuThemes.${(selectedValue as ThemeDefinition).id}`) }}
                                                <Badge v-if="(selectedValue as ThemeDefinition).criteria" class="-my-1">限時</Badge>
                                            </HStack>
                                        </AppSelect.Value>
                                        <AppSelect.Placeholder />
                                        <AppSelect.Cue />
                                    </AppSelect.Activator>

                                    <AppSelect.Content>
                                        <AppSelect.Item v-for="theme in themes" :key="theme.id" :value="theme">
                                            <HStack alignment="center" :spacing="1">
                                                {{ $t(`settings.ui.mofuThemes.${theme.id}`) }}
                                                <Badge v-if="theme.criteria" class="-my-1">限時</Badge>
                                            </HStack>
                                        </AppSelect.Item>
                                    </AppSelect.Content>
                                </AppSelect.Root>
                            </SettingsItem>

                            <SettingsItem>
                                <template #label>
                                    <span>{{ $t("settings.ui.darkMode") }}</span>
                                    <ExperimentalBadge />
                                </template>
                                <Switch v-model="darkMode" class="mr-5" />
                            </SettingsItem>

                            <SettingsItem v-if="isAccentTheme" :label="$t('settings.ui.accentColor')">
                                <div class="flex flex-row gap-2 mr-5">
                                    <div v-for="color in colors"
                                        class="bg-accent-500 w-7 h-7 border-accent-530 border-2 rounded-md hover:bg-accent-450 hover:scale-[1.05] transition duration-200 cursor-pointer outline-sky-300"
                                        :class="color.hue == accentProfile.hue && color.saturation == accentProfile.saturation ? 'outline-4' : ''"
                                        :style="{ '--mofu-accent-color-h': `${color.hue}deg`, '--mofu-accent-color-s': `${color.saturation}%` }"
                                        @click="applyAccent(color)">
                                    </div>
                                </div>
                            </SettingsItem>
                        </SettingsGroup>

                        <SettingsGroup>
                            <SettingsItem :label="$t('settings.ui.mofuWindowStyle')">
                                <AppSelect.Root v-model="visualStyle" :mandatory="true" :multiple="false">
                                    <AppSelect.Activator class="grow mr-5">
                                        <AppSelect.Value v-slot="{ selectedValue }">
                                            {{ $t(`settings.ui.mofuWindowStyles.${(selectedValue as VisualStyle).id}`) }}
                                        </AppSelect.Value>
                                        <AppSelect.Placeholder />
                                        <AppSelect.Cue />
                                    </AppSelect.Activator>

                                    <AppSelect.Content>
                                        <template v-for="visual in visualStyles" :key="visual.id">
                                            <AppSelect.Item :value="visual">
                                                {{ $t(`settings.ui.mofuWindowStyles.${visual.id}`) }}
                                            </AppSelect.Item>
                                        </template>
                                    </AppSelect.Content>
                                </AppSelect.Root>
                            </SettingsItem>
                        </SettingsGroup>
                    </SettingsPage>

                    <!-- MARK: Tab: Others -->
                    <SettingsPage v-if="tabKey === 'others'" key="others">
                        <SettingsGroup>
                            <SettingsItem :label="$t('settings.others.language')">
                                <AppSelect.Root v-model="languageConfig" :mandatory="true" :multiple="false">
                                    <AppSelect.Activator class="grow mr-5">
                                        <AppSelect.Value v-slot="{ selectedValue }">
                                                {{ `${$te("language.name", selectedValue as string) ? $t("language.name", 0, { locale: selectedValue as string }) : selectedValue as string}` }}
                                        </AppSelect.Value>
                                        <AppSelect.Placeholder />
                                        <AppSelect.Cue />
                                    </AppSelect.Activator>

                                    <AppSelect.Content>
                                        <template v-for="lang in $i18n.availableLocales" :key="lang">
                                            <AppSelect.Item :value="lang" :lang="lang">
                                                {{ `${$te("language.name", lang) ? $t("language.name", 0, { locale: lang }) : lang}` }}
                                            </AppSelect.Item>
                                        </template>
                                    </AppSelect.Content>
                                </AppSelect.Root>
                            </SettingsItem>
                        </SettingsGroup>

                        <VStack alignment="leading" class="px-1">
                            <button class="bg-[#f003] hover:bg-[#f005] text-red-800 dark:text-red-300 text-sm px-3 py-2 rounded-md transition cursor-pointer"
                                @click="landingImportDialogOpen = true">匯入 OneComme 設定</button>
                        </VStack>

                        <AppAlertDialog.Root v-model="landingImportDialogOpen">
                            <AppAlertDialog.Content>
                                <AppAlertDialog.SubContent>
                                    <AppAlertDialog.Description class="px-2">
                                        <MofuChatBrand class="pb-3 pt-1" />
                                        <p>{{ $t("dialogs.importOneCommeConfig.line1", [PRODUCT_NAME]) }}</p>
                                        <p>{{ $t("dialogs.importOneCommeConfig.line2", [PRODUCT_NAME]) }}</p>
                                    </AppAlertDialog.Description>
                                </AppAlertDialog.SubContent>
                                <AppAlertDialog.ActionBar>
                                    <AppAlertDialog.Cancel>{{ $t("general.actions.back") }}</AppAlertDialog.Cancel>
                                    <AppAlertDialog.Action @click="importFromOneComme()">{{ $t("dialogs.landing.import") }}</AppAlertDialog.Action>
                                </AppAlertDialog.ActionBar>
                            </AppAlertDialog.Content>
                        </AppAlertDialog.Root>

                        <AppAlertDialog.Root v-model="landingImportInProgressDialogOpen">
                            <AppAlertDialog.Content>
                                <AppAlertDialog.SubContent>
                                    <AppAlertDialog.Description class="px-2">
                                        <MofuChatBrand class="pb-3 pt-1" />
                                        <HStack alignment="center" :spacing="2">
                                            <FontAwesome.CircleNotch class="w-9 animate-spin" />
                                            <p>{{ $t("dialogs.importOneCommeConfig.inProgress") }}</p>
                                        </HStack>
                                    </AppAlertDialog.Description>
                                </AppAlertDialog.SubContent>
                            </AppAlertDialog.Content>
                        </AppAlertDialog.Root>

                        <AppAlertDialog.Root v-model="landingStep2DialogOpen">
                            <AppAlertDialog.Content>
                                <AppAlertDialog.SubContent>
                                    <AppAlertDialog.Description class="px-2">
                                        <MofuChatBrand class="pb-3 pt-1" />
                                        <p>{{ $t("dialogs.importOneCommeConfig.completed") }}</p>
                                    </AppAlertDialog.Description>
                                </AppAlertDialog.SubContent>
                                <AppAlertDialog.ActionBar>
                                    <AppAlertDialog.Cancel>{{ $t("general.actions.ok") }}</AppAlertDialog.Cancel>
                                </AppAlertDialog.ActionBar>
                            </AppAlertDialog.Content>
                        </AppAlertDialog.Root>
                    </SettingsPage>
                </TransitionGroup>
            </VStack>
        </HStack>
    </ContainerFrame>
</template>