<script setup lang="ts">
import { Backend } from '@/backend';
import { AppSelect } from '@/components/ui/select';
import SettingsControl from '@/components/ui/settings/SettingsControl.vue';
import SettingsGroup from '@/components/ui/settings/SettingsGroup.vue';
import SettingsItem from '@/components/ui/settings/SettingsItem.vue';
import SettingsItemContainer from '@/components/ui/settings/SettingsItemContainer.vue';
import HStack from '@/components/ui/view/HStack.vue';
import Badge from '@/components/ui/widgets/Badge.vue';
import Button from '@/components/ui/widgets/Button.vue';
import ColorPicker from '@/components/ui/widgets/ColorPicker.vue';
import ColorSlider from '@/components/ui/widgets/ColorSlider.vue';
import DevModeBadge from '@/components/ui/widgets/DevModeBadge.vue';
import Slider from '@/components/ui/widgets/Slider.vue';
import Switch from '@/components/ui/widgets/Switch.vue';
import { makeConfigRef, useDevMode } from '@/composables/config';
import { AccentProfile, Toggleable } from '@/stores/config';
import { Utils } from '@/utils';
import { RGBColor } from '@onecomme.com/onesdk/types/Color';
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
    { hue: 192, saturation: 21 },
    { hue: 226, saturation: 21 },
    { hue: 272, saturation: 25 },
];

const accentProfile = makeConfigRef({
    getFromConfig(c) {
        return c.config.ui.accentProfile;
    },
    defaultValue(): AccentProfile {
        return { hue: 340, saturation: 27 };
    },
});

const accentColor = makeConfigRef({
    getFromConfig(c) {
        return c.config.ui.accentProfile;
    },
    defaultValue(): RGBColor {
        const [r, g, b] = Utils.hslToRgb(340 / 360, 27 / 100, 0.5);
        return { r, g, b };
    },
    serialize(data) {
        const [h, s] = Utils.rgbToHsl(data.r, data.g, data.b);
        return { hue: h * 360, saturation: s * 100 };
    },
    deserialize(data) {
        const [r, g, b] = Utils.hslToRgb(data.hue / 360, data.saturation / 100, 0.5);
        return { r, g, b };
    },
});

const colorPalettePresets = [
    {
        name: "default",
        run: () => { 
            accentProfile.value = {
                hue: 336.2,
                saturation: 28.8,
            };
            secondaryAccentProfile.value = {
                enabled: true,
                hue: 326.2,
                saturation: 45.5,
            };
        }
    },
    {
        name: "axeria",
        run: () => { 
            themeConfig.value = themes.value[0];
            darkMode.value = false;
            accentProfile.value = {
                hue: 114.3,
                saturation: 8.2
            };
            secondaryAccentProfile.value = {
                enabled: true,
                hue: 39,
                saturation: 56,
            };
        }
    },
    {
        name: "amemiyarin-1",
        run: () => { 
            themeConfig.value = themes.value[0];
            darkMode.value = false;
            accentProfile.value = {
                hue: 109.0,
                saturation: 19.4
            };
            secondaryAccentProfile.value = {
                enabled: true,
                hue: 69.5,
                saturation: 24.7
            };
        }
    },
    {
        name: "amemiyarin-2",
        run: () => { 
            themeConfig.value = themes.value[0];
            darkMode.value = true;
            accentProfile.value = {
                hue: 69.5,
                saturation: 19.4
            };
            secondaryAccentProfile.value = {
                enabled: true,
                hue: 110.9,
                saturation: 13.0
            };
        }
    },
    {
        name: "purple-magenta",
        run: () => { 
            themeConfig.value = themes.value[0];
            accentProfile.value = {
                hue: 272.38,
                saturation: 24.9
            };
            secondaryAccentProfile.value = {
                enabled: true,
                hue: 331.89,
                saturation: 56.0
            };
        }
    },
    {
        name: "cyan-orange",
        run: () => { 
            themeConfig.value = themes.value[0];
            darkMode.value = false;
            accentProfile.value = {
                hue: 191.25,
                saturation: 44.09
            };
            secondaryAccentProfile.value = {
                enabled: true,
                hue: 41.0,
                saturation: 85.8
            };
        },
    }
];

const secondaryPresets = computed(() => {
    const { r, g, b } = accentColor.value;
    const [h, s] = Utils.rgbToHsl(r, g, b);

    const saturation = 56; // Math.round(s * 100);

    return [
        { hue: Math.round(h * 360) - 90, saturation },
        { hue: Math.round(h * 360) - 75, saturation },
        { hue: Math.round(h * 360) - 60, saturation },
        { hue: Math.round(h * 360) + 60, saturation },
        { hue: Math.round(h * 360) + 75, saturation },
        { hue: Math.round(h * 360) + 90, saturation },
    ];
});

const useSecondaryAccentProfile = makeConfigRef({
    getFromConfig(c) {
        return c.config.ui.secondaryAccentProfile.enabled;
    },
    defaultValue() {
        return false;
    },
});

const secondaryAccentProfile = makeConfigRef({
    getFromConfig(c) {
        return c.config.ui.secondaryAccentProfile;
    },
    defaultValue(): Toggleable<AccentProfile> {
        return { enabled: false, hue: 340, saturation: 27 };
    },
});

const secondaryAccentColor = makeConfigRef({
    getFromConfig(c) {
        return c.config.ui.secondaryAccentProfile;
    },
    defaultValue(): RGBColor {
        const [r, g, b] = Utils.hslToRgb(340 / 360, 27 / 100, 0.5);
        return { r, g, b };
    },
    serialize(data) {
        const [h, s] = Utils.rgbToHsl(data.r, data.g, data.b);
        return { enabled: useSecondaryAccentProfile.value, hue: h * 360, saturation: s * 100 };
    },
    deserialize(data) {
        const [r, g, b] = Utils.hslToRgb(data.hue / 360, data.saturation / 100, 0.5);
        return { r, g, b };
    },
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

function applySecondaryAccent(color: { hue: number, saturation: number }) {
    secondaryAccentProfile.value = {
        enabled: useSecondaryAccentProfile.value,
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
                <HStack alignment="center" :spacing="2">
                    <div v-for="color in colors"
                        class="bg-accent-500 size-7 border-accent-530 border-2 rounded-md hover:bg-accent-450 hover:scale-[1.05] transition duration-200 cursor-pointer outline-sky-300"
                        :class="Math.abs(color.hue - accentProfile.hue) < 2 && Math.abs(color.saturation - accentProfile.saturation) < 2 ? 'outline-4' : ''"
                        :style="{ '--mofu-accent-color-h': `${color.hue}deg`, '--mofu-accent-color-s': `${color.saturation}%` }"
                        @click="applyAccent(color)">
                    </div>

                    <ColorPicker v-model="accentColor" />
                </HStack>
            </SettingsControl>
        </SettingsItem>
    </SettingsGroup>

    <SettingsGroup v-if="themeConfig?.id === 'accent'" label="副色調" footer="使用副色調可以避免配色過於單調。">
        <SettingsItem label="使用副色調作為強調色">
            <SettingsControl>
                <Switch v-model="useSecondaryAccentProfile" />
            </SettingsControl>
        </SettingsItem>

        <SettingsItem v-if="useSecondaryAccentProfile" label="副色調">
            <SettingsControl>
                <HStack alignment="center" :spacing="2">
                    <div v-for="color in secondaryPresets"
                        class="bg-accent-500 size-7 border-accent-530 border-2 rounded-md hover:bg-accent-450 hover:scale-[1.05] transition duration-200 cursor-pointer outline-sky-300"
                        :class="Math.abs(color.hue - secondaryAccentProfile.hue) < 2 && Math.abs(color.saturation - secondaryAccentProfile.saturation) < 2 ? 'outline-4' : ''"
                        :style="{ '--mofu-accent-color-h': `${color.hue}deg`, '--mofu-accent-color-s': `${color.saturation}%` }"
                        @click="applySecondaryAccent(color)">
                    </div>

                    <ColorPicker v-model="secondaryAccentColor" />
                </HStack>
            </SettingsControl>
        </SettingsItem>
    </SettingsGroup>

    <SettingsGroup v-if="devMode">
        <template #label>
            <HStack :spacing="2">
                <span>配色預設集</span>
                <DevModeBadge />
            </HStack>
        </template>

        <SettingsItemContainer class="px-3 py-2">
            <HStack :spacing="2" class="flex-wrap max-w-full">
                <Button v-for="palette in colorPalettePresets" @click="palette.run()">{{ palette.name }}</Button>
            </HStack>
        </SettingsItemContainer>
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