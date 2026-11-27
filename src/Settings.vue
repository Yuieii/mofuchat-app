<script setup lang="ts">
import { computed, onMounted, ref, toRef, TransitionGroup, watch, WatchCallback, WatchHandle, WatchSource, WritableComputedOptions } from "vue";
import "./assets/scss/style.scss";

import TitleBar from "./components/TitleBar.vue";
import { AppSelect } from "./components/ui/select/index.ts";
import Slider from "./components/ui/widgets/Slider.vue";
import SettingsGroup from "./components/ui/settings/SettingsGroup.vue";
import SettingsItem from "./components/ui/settings/SettingsItem.vue";
import Switch from "./components/ui/widgets/Switch.vue";
import { platform, version } from "@tauri-apps/plugin-os";
import { ConfigModel, ConfigStore, MofuConfig, SpeechDictionary, useConfig } from "./stores/config.ts";
import SettingsPage from "./components/ui/settings/SettingsPage.vue";
import {useAccentStyle, useDebouncedComputed, useDebouncedRef, useTheme, useWindowStyling} from "./composables/index.ts";
import { fromBackendToJs, fromJsToBackend } from "./i18n/index.ts";
import { useI18n } from "vue-i18n";
import SpeechDictionaryList from "./components/SpeechDictionaryList.vue";
import ExperimentalBadge from "./components/ui/widgets/ExperimentalBadge.vue";
import { makeConfigRef, makeDictRef } from "./composables/config.ts";

const i18n = useI18n();

const tabs = [
    { icon: "", translationKey: "speech" },
    // { icon: "", translationKey: "comments" },
    // { icon: "", translationKey: "site" },
    { icon: "", translationKey: "ui" },
    // { icon: "", translationKey: "notification" },
    // { icon: "", translationKey: "api" },
    { icon: "", translationKey: "others" },
];

const { theme, isLight, isAccentTheme } = useTheme();

const inactiveTabClasses = computed(() => {
    const common = "rounded-lg px-3 py-2 transition duration-100 hover:scale-[1.02] active:scale-[1]".split(" ");
    let useAccent = false;
    switch (theme.value) {
        case "leonida":
            common.push("text-accent-600 hover:bg-accent-100 hover:bg-accent-alpha-80 active:bg-accent-200");
            break;
        default:
            useAccent = true;
            break;
    }
        
    if (useAccent && isAccentTheme.value) {
        if (isLight.value) {
            common.push("text-accent-600 hover:bg-accent-100 hover:bg-accent-alpha-80 active:bg-accent-200");
        } else {
            common.push("text-accent-200 hover:text-white hover:bg-accent-200 hover:bg-accent-alpha-20 active:text-white active:bg-accent-200 active:bg-accent-alpha-50");
        }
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
    const ver = version().split(".").map(c => parseInt(c));
    if (ver[0] < 10) return false;
    if (ver[1] > 0 || (ver[1] == 0 && ver[2] >= 22000)) return true;
    return false;
}

const visualStyles: VisualStyle[] = [
    { id: "normal",   platform: ["windows", "macos"] },
    { id: "acrylic",  platform: ["windows"], requirement: () => parseInt(version().split(".")[0]) >= 10},
    { id: "mica",     platform: ["windows"], requirement: isWindows11 },
    { id: "vibrancy", platform: ["macos"] },
    { id: "glass",    platform: ["macos"], requirement: () => parseInt(version().split(".")[0]) >= 26 },
].filter(c => c.platform.includes(platform()) && (!c.requirement || c.requirement()));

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

const speechDict = makeDictRef({
    getFromConfig(container) {
        return container.dictionary;
    },
    defaultValue() {
        return [] as [from: string, to: string][];
    },
});

const commentCharacterLimit = ref(false);
const usernameCharacterLimit = ref(false);

// MARK: Category: UI
// const darkMode = ref(false);

const darkMode = makeConfigRef({
    getFromConfig(c) {
        return c.config.app.darkMode;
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
            return c.config.mofu.windowStyle;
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
    },
    serialize(data) {
        return fromJsToBackend(data);
    },
    deserialize(data) {
        return fromBackendToJs(data);
    },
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
        return c.config.mofu.accentProfile;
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
</script>

<style lang="scss" scoped>
.tab-content-enter-from, .tab-content-leave-to {
    opacity: 0;
    order: 2;
}
.tab-content-enter-from {
    transform: translateX(60px);
}
.tab-content-leave-to {
    transform: translateX(-60px);
}
.tab-content-enter-to, .tab-content-leave-from {
    opacity: 1;
    order: 1;
    transform: none;
}
.tab-content-move, .tab-content-enter-active, .tab-content-leave-active {
    transition: opacity 0.2s, transform 0.5s;
    transition-timing-function: cubic-bezier(.06,.83,.42,.99)
}
.tab-content-leave-active {
    position: absolute;
    width: 100%;
}
</style>

<template>
    <div class="flex flex-col min-h-0 min-w-0 h-screen max-h-screen overscroll-none overflow-hidden" 
        :class="defaultBackground"
        :style="accentStyle">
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

        <!-- MARK: Title bar -->

        <main class="@container-[inline-size] w-full flex flex-row grow items-stretch basis-full min-h-0 min-w-0 mx-auto" :class="maxWSize">
            <!-- MARK: Tab sidebar -->
            <div class="flex flex-col h-full max-h-full overflow-x-hidden overflow-y-auto w-[33cqi] border-r-1 border-[#0002]">
                <div class="flex flex-col gap-1 p-3">
                    <template v-for="(tab, index) in tabs" :key="index">
                        <div :class="index == tabIndex ? activeTabClasses : inactiveTabClasses" @click="tabIndex = index">
                            {{ $t(`settings.categories.${tabs[index].translationKey}`) }}
                        </div>
                    </template>
                </div>
            </div>

            <!-- MARK: Tab content -->
            <div class="grow relative flex flex-col h-full items-stretch max-h-full overflow-x-hidden overflow-y-auto">
                <TransitionGroup name="tab-content">
                    <!-- MARK: Tab: Speech -->
                    <SettingsPage v-if="tabKey === 'speech'" key="speech">
                        <SettingsGroup>
                            <SettingsItem :label="$t('settings.speech.voice')">
                                <AppSelect.Root v-model="speechVoice" :mandatory="true" :multiple="false">
                                    <AppSelect.Activator class="grow">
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
                                <Slider :min="0" :max="1" :step="0.01" v-model="speechVolume" class="grow" />
                            </SettingsItem>
                            <SettingsItem :label="$t('settings.speech.rate')">
                                <Slider :min="0" :max="10" :step="0.1" v-model="speechRate" class="grow" />
                            </SettingsItem>
                            <SettingsItem :label="$t('settings.speech.pitch')">
                                <Slider :min="0" :max="2" :step="0.1" v-model="speechPitch" class="grow" />
                            </SettingsItem>
                        </SettingsGroup>

                        <!-- <SettingsGroup>
                            <SettingsItem :label="$t('settings.speech.commentCharacterLimit')">
                                <Switch v-model="commentCharacterLimit" />
                            </SettingsItem>
                            <SettingsItem v-if="commentCharacterLimit">
                                <input type="number" :min="0" :max="50" :value="50" />
                            </SettingsItem>
                        </SettingsGroup>

                        <SettingsGroup>
                            <SettingsItem :label="$t('settings.speech.usernameCharacterLimit')">
                                <Switch v-model="usernameCharacterLimit" />
                            </SettingsItem>
                            <SettingsItem v-if="usernameCharacterLimit">
                                <input type="number" :min="0" :max="50" :value="50" />
                            </SettingsItem>
                        </SettingsGroup> -->

                        <SettingsGroup :label="$t('settings.speech.speechReplacement')">
                            <SpeechDictionaryList :entries="speechDict" />
                        </SettingsGroup>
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
                            <SettingsItem :label="$t('settings.ui.darkMode')">
                                <Switch v-model="darkMode" />
                            </SettingsItem>

                            <SettingsItem :label="$t('settings.ui.accentColor')">
                                <div class="flex flex-row gap-2">
                                    <div v-for="color in colors"
                                        class="bg-accent-500 w-7 h-7 border-accent-530 border-2 rounded-md hover:bg-accent-450 hover:scale-[1.05] transition duration-200 cursor-pointer outline-sky-300"
                                        :class="color.hue == accentProfile.hue && color.saturation == accentProfile.saturation ? 'outline-4' : ''"
                                        :style="{ '--mofu-accent-color-h': `${color.hue}deg`, '--mofu-accent-color-s': `${color.saturation}%` }"
                                        @click="applyAccent(color)">
                                    </div>
                                </div>
                            </SettingsItem>

                            <SettingsItem :label="$t('settings.ui.mofuWindowStyle')">
                                <AppSelect.Root v-model="visualStyle" :mandatory="true" :multiple="false">
                                    <AppSelect.Activator class="grow">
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
                                    <AppSelect.Activator class="grow">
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
                    </SettingsPage>
                </TransitionGroup>
            </div>
        </main>
    </div>
</template>