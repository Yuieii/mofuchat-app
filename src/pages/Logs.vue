<script setup lang="ts">
import { Backend, Commands } from "@/backend";
import { useConfig } from "@/stores/config.ts";
import { LogEntry, LogLevel, useLogging } from "@/plugins/logging.ts";

import { computed, onMounted, watch } from "vue";
import { useAccentStyle, useDebouncedRefNoTemp, useWindowStyling } from "@/composables";
import { FontAwesome } from "@/components/ui/icons";
import TitleBar from "@/components/TitleBar.vue";
import VStack from "@/components/ui/view/VStack.vue";
import HStack from "@/components/ui/view/HStack.vue";
import { useI18n } from "vue-i18n";

const i18n = useI18n();
useConfig();

const { entries } = useLogging();
const { defaultBackground } = useWindowStyling();

const { accentStyle } = useAccentStyle();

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

watch(() => i18n.locale.value, () => { 
    Backend.window.setTitle(i18n.t("menu.main.others.debugLogs"));
}, {
    immediate: true
});

onMounted(async () => {
    const threshold = 1000;
    const remoteEntries = await Commands.readLogs();
    if (remoteEntries.length > threshold) {
        remoteEntries.splice(0, remoteEntries.length - threshold);
    }
    entries.value.splice(0, 0, ...remoteEntries);
});
</script>

<template>
    <VStack alignment="leading" class="min-h-0 min-w-0 h-screen max-h-screen overscroll-none overflow-hidden"
        :class="defaultBackground"
        :style="accentStyle">
        <TitleBar :title="$t('menu.main.others.debugLogs')" />

        <VStack tag="main" alignment="leading" class="@container-[inline-size] w-full shrink! items-stretch basis-full min-h-0 min-w-0 mx-auto text-sm">
            <HStack alignment="center" class="p-3 bg-accent-300 bg-accent-alpha-10 border-b-1 border-accent-600 border-accent-alpha-30 text-accent-600 fill-accent-600 dark:text-accent-400 dark:fill-accent-400 shadow-accent-500 shadow-accent-alpha-50 shadow-[0_0_1em]">
                <HStack alignment="center" class="grow! bg-accent-0 bg-accent-alpha-70 dark:bg-accent-800 dark:bg-accent-alpha-50 border border-accent-500 border-accent-alpha-50 rounded-md">
                    <FontAwesome.MagnifyingGlass class="m-2 h-4" />
                    <input class="py-1.5 outline-none" type="text" placeholder="Filter (regex)" v-model="regexInput">
                </HStack>
            </HStack>

            <div class="flex flex-col-reverse divide-y-1 overflow-x-hidden overflow-y-auto dark:text-white">
                <VStack class="divide-y-1 dark:text-white">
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
                </VStack>
            </div>
        </VStack>
    </VStack>
</template>