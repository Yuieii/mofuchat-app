<script setup lang="ts">
import { Backend } from '@/backend';
import { AppSelect } from '@/components/ui/select';
import SettingsControl from '@/components/ui/settings/SettingsControl.vue';
import SettingsGroup from '@/components/ui/settings/SettingsGroup.vue';
import SettingsItem from '@/components/ui/settings/SettingsItem.vue';
import HStack from '@/components/ui/view/HStack.vue';
import Badge from '@/components/ui/widgets/Badge.vue';
import ColorSlider from '@/components/ui/widgets/ColorSlider.vue';
import DevModeBadge from '@/components/ui/widgets/DevModeBadge.vue';
import Slider from '@/components/ui/widgets/Slider.vue';
import Switch from '@/components/ui/widgets/Switch.vue';
import { makeConfigRef, useDevMode } from '@/composables/config';
import { Utils } from '@/utils';
import { computed } from 'vue';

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
        { id: "acrylic", platform: ["windows"], requirement: () => Backend.type === "tauri" && parseInt(version.split(".")[0]) >= 10 },
        { id: "mica", platform: ["windows"], requirement: () => Backend.type === "tauri" && isWindows11() },
        { id: "vibrancy", platform: ["macos"] },
        { id: "glass", platform: ["macos"], requirement: () => Backend.type === "tauri" && parseInt(version.split(".")[0]) >= 26 },
    ].filter(c => c.platform.includes(platform) && (!c.requirement || c.requirement()));
})();

interface ThemeDefinition {
    id: string;
    forceScheme?: boolean;
    forceAccent?: boolean;
    criteria?: () => boolean;
}

const colors = [
    { hue: 336, saturation: 29 },
    { hue: 0, saturation: 20 },
    { hue: 37, saturation: 24 },
    { hue: 72, saturation: 25 },
    { hue: 109, saturation: 19 },
    { hue: 168, saturation: 17 },
    { hue: 192, saturation: 21 },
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

const accentHue = makeConfigRef({
    getFromConfig(c) {
        return c.config.ui.accentProfile.hue;
    },
    defaultValue() {
        return 340;
    },
    debounce: 100,
});

const accentSaturation = makeConfigRef({
    getFromConfig(c) {
        return c.config.ui.accentProfile.saturation;
    },
    defaultValue() {
        return 27;
    },
    debounce: 100,
});

function getHueGradient() {
    const stops = <string[]>[];
    const stopsCount = 16;
    for (let i = 0; i <= stopsCount; i++) { 
        const deg = i / stopsCount * 360;
        const color = Utils.hsvToRgb(
            deg / 360,
            1,
            1
        );
        stops.push(`rgb(${color[0]} ${color[1]} ${color[2]})`);
    }

    const joined = stops.join(", ");
    return `linear-gradient(to right, ${joined})`;
}

// const accentProfile = ref({ hue: 340, saturation: 27 });

function applyAccent(color: { hue: number, saturation: number }) {
    accentProfile.value = {
        ...color
    };
}

const darkMode = makeConfigRef({
    getFromConfig(c) {
        return c.config.ui.darkMode;
    },
    defaultValue() {
        return false;
    },
});

const themes = computed(() => ([
    { id: "accent" },
    { id: "leonida", forceAccent: true },
    { id: "frappe" },
    { id: "macchiato" },
    { id: "mocha" },
    { id: "midnight", forceAccent: true, forceScheme: true, criteria: () => darkMode.value },
] as ThemeDefinition[]));

const themesDisplayed = computed(() => themes.value.filter(t => !t.criteria || (!!t.criteria && t.criteria())));

const themeConfig = makeConfigRef({
    getFromConfig(c) {
        return c.config.ui.theme;
    },
    defaultValue() {
        return themes.value[0];
    },
    deserialize(data) {
        return themes.value.find(t => t.id === data);
    },
    serialize(data) {
        return data.id;
    },
});

const { devMode } = useDevMode();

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

</script>

<template>
    <SettingsGroup :label="$t('settings.ui.settingGroups.theme.heading')" :footer="$t('settings.ui.settingGroups.theme.footer')">
        <SettingsItem :label="$t('settings.ui.mofuTheme')">
            <SettingsControl>
                <AppSelect.Root v-model="themeConfig" :mandatory="true" :multiple="false" class="shrink-1000">
                    <AppSelect.Activator>
                        <AppSelect.Value v-slot="{ selectedValue }">
                            <HStack alignment="center" :spacing="1" class="shrink-1000 overflow-clip max-w-full min-w-0">
                                {{ $t(`settings.ui.mofuThemes.${(selectedValue as ThemeDefinition).id}`) }}
                                <Badge v-if="(selectedValue as ThemeDefinition).criteria" class="-my-1">限定</Badge>
                            </HStack>
                        </AppSelect.Value>
                        <AppSelect.Placeholder />
                        <AppSelect.Cue />
                    </AppSelect.Activator>

                    <AppSelect.Content>
                        <AppSelect.Item v-for="theme in themesDisplayed" :key="theme.id" :value="theme">
                            <HStack alignment="center" :spacing="1">
                                {{ $t(`settings.ui.mofuThemes.${theme.id}`) }}
                                <Badge v-if="theme.criteria" class="-my-1">限定</Badge>
                            </HStack>
                        </AppSelect.Item>
                    </AppSelect.Content>
                </AppSelect.Root>
            </SettingsControl>
        </SettingsItem>

        <SettingsItem v-if="!themeConfig?.forceScheme">
            <template #label>
                <span>{{ $t("settings.ui.darkMode") }}</span>
            </template>
            <SettingsControl>
                <Switch v-model="darkMode" />
            </SettingsControl>
        </SettingsItem>

        <SettingsItem v-if="!themeConfig?.forceAccent" :label="$t('settings.ui.accentColor')">
            <SettingsControl>
                <div class="flex flex-row gap-2">
                    <div v-for="color in colors"
                        class="bg-accent-500 w-7 h-7 border-accent-530 border-2 rounded-md hover:bg-accent-450 hover:scale-[1.05] transition duration-200 cursor-pointer outline-sky-300"
                        :class="color.hue == accentProfile.hue && color.saturation == accentProfile.saturation ? 'outline-4' : ''"
                        :style="{ '--mofu-accent-color-h': `${color.hue}deg`, '--mofu-accent-color-s': `${color.saturation}%` }"
                        @click="applyAccent(color)">
                    </div>
                </div>
            </SettingsControl>
        </SettingsItem>
    </SettingsGroup>

    <SettingsGroup v-if="devMode && !themeConfig?.forceAccent">
        <template #label>
            <HStack :spacing="2">
                <span>主色系微調</span>
                <DevModeBadge />
            </HStack>
        </template>
        <SettingsItem label="色相">
            <SettingsControl class="grow-100">
                <ColorSlider :min="0" :max="360" class="grow mx-0!" :gradient="getHueGradient()" :thumb-color="`hsl(${accentHue}deg 100% 50%)`" v-model="accentHue" />
            </SettingsControl>
        </SettingsItem>
        <SettingsItem label="飽和度">
            <SettingsControl class="grow-100">
                <Slider class="grow" :min="0" :max="50" v-model="accentSaturation" />
            </SettingsControl>
        </SettingsItem>

        <template #footer>
            <span>不建議使用飽和度過高的顏色，可能造成不適。</span>
        </template>
    </SettingsGroup>

    <SettingsGroup>
        <SettingsItem :label="$t('settings.ui.mofuWindowStyle')">
            <SettingsControl class="grow">
                <AppSelect.Root v-model="visualStyle" :mandatory="true" :multiple="false">
                    <AppSelect.Activator>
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
            </SettingsControl>
        </SettingsItem>
    </SettingsGroup>
</template>