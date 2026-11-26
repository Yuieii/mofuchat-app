<script setup lang="ts">
import {computed, onMounted, ref} from "vue";
import {useDebouncedRefNoTemp, useTheme, useWindowStyling} from "./composables";
import {ConfigStore, useConfig} from "./stores/config.ts";
import {useI18n} from "vue-i18n";
import {LogEntry, LogLevel, parseEntry, useLogging} from "./plugins/logging.ts";
import {FontAwesome} from "./components/ui/icons";

import {Commands} from "./commands.ts";

import TitleBar from "./components/TitleBar.vue";

useConfig();

const { locale } = useI18n();
const { entries } = useLogging();
const { defaultBackground } = useWindowStyling();
const { isLight } = useTheme();

const accentStyle = computed(() => {
    const config = ConfigStore.data?.config.mofu;
    if (!config) return {};

    return {
        "--mofu-accent-color-h": `${config.accentProfile.hue}deg`,
        "--mofu-accent-color-s": `${config.accentProfile.saturation}%`,
    }
});

const regexInput = useDebouncedRefNoTemp("", 300);

const totalEntries = computed(() => {
    return entries.value.filter(d => d.target.match(regexInput.value) || d.message.match(regexInput.value));
});

function getDateTimeString(item: LogEntry) {
    /*
        calendar?: string | undefined;
        dayPeriod?: "narrow" | "short" | "long" | undefined;
        numberingSystem?: string | undefined;

        dateStyle?: "full" | "long" | "medium" | "short" | undefined;
        timeStyle?: "full" | "long" | "medium" | "short" | undefined;
        hourCycle?: "h11" | "h12" | "h23" | "h24" | undefined;
    */
    // const format = new Intl.DateTimeFormat(locale.value, {
    //     dateStyle: "long",
    //     timeStyle: "long",
    // });
    //
    // return format.format(item.timestamp);

    return item.timestamp.toISOString();
}

function getLevelClasses(item: LogEntry) {
    switch (item.level) {
        case LogLevel.Warn:
            return "bg-[#ffb87a33]";

        case LogLevel.Error:
            return "bg-[#ff8c8c33]";

        case LogLevel.Trace:
            return "opacity-40";

        default:
            return "";
    }
}

onMounted(async () => {
    const logFile = await Commands.readLogs();
    const matches = logFile.match(/(?:^|\n)\[(.*?)\]\[(.*?)\]\[(.*?)\]\[(?:.*?)\]\s(.*)/g);
    if (!matches) return;

    const threshold = 1000;
    const remoteEntries = matches.map(m => parseEntry(m)).filter(m => typeof m !== "undefined");
    if (remoteEntries.length > threshold) {
        remoteEntries.splice(0, remoteEntries.length - threshold);
    }
    entries.value.splice(0, 0, ...remoteEntries);
});
</script>

<template>
    <div class="flex flex-col min-h-0 min-w-0 h-screen max-h-screen overscroll-none overflow-hidden"
        :class="isLight ? `${defaultBackground} scheme-only-light` : `${defaultBackground} scheme-only-dark`"
        :style="accentStyle">
        <TitleBar :title="$t('menu.main.others.debugLogs')" />

        <main class="@container-[inline-size] w-full flex flex-col grow items-stretch basis-full min-h-0 min-w-0 mx-auto text-sm">
            <div class="flex flex-row p-3 text-accent-600 fill-accent-600 dark:text-accent-400 dark:fill-accent-400">
                <div class="grow flex flex-row bg-accent-0 bg-accent-alpha-70 dark:bg-accent-800 dark:bg-accent-alpha-50 border border-accent-500 border-accent-alpha-50 rounded-md items-center">
                    <FontAwesome.MagnifyingGlass class="m-2 h-4" />
                    <input class="py-1.5 outline-none" type="text" placeholder="Filter (regex)" v-model="regexInput">
                </div>
            </div>

            <div class="flex flex-col-reverse divide-y-1 overflow-x-hidden overflow-y-auto dark:text-white">
                <div class="flex flex-col divide-y-1 dark:text-white">
                    <div v-for="item in totalEntries"
                        class="border-accent-500 border-accent-alpha-30 py-1 flex flex-col font-mono!"
                        :class="getLevelClasses(item)">
                        <div class="px-3 flex flex-row text-xs opacity-70 items-center">
                            <span>{{ getDateTimeString(item) }}</span>
                            <span class="mx-2 h-3 w-[1px] bg-black opacity-40"></span>
                            <span>{{ LogLevel[item.level].toLowerCase() }}</span>
                        </div>
                        <div class="px-3 flex flex-col select-text min-w-0 overflow-x-auto scrollbar-none">
                            <div>
                                <span class="text-accent-500">[{{ item.target }}]: </span>
                                <span>{{ item.message }}</span>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </main>
    </div>
</template>