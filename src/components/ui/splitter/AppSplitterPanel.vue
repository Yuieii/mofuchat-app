<script setup lang="ts">
import { Splitter, SplitterPanelProps } from "@vuetify/v0";
import { useTheme } from "@/composables";

const { defaultSize, minSize, maxSize } = defineProps<SplitterPanelProps>();
const { isLight } = useTheme();
</script>

<template>
    <Splitter.Panel :default-size="defaultSize" :min-size="minSize" :max-size="maxSize" v-bind="$attrs">
        <div class="flex w-full h-full max-w-full max-h-full min-w-0 min-h-0 overflow-auto">
            <div class="flex flex-row w-full min-w-0 min-h-0 align-stretch justify-stretch p-1">
                <div class="flex flex-col w-full min-w-0 min-h-0 align-stretch justify-stretch shadow-[0_0_1em] rounded-lg overflow-hidden bg-accent-surface-subtle shadow-accent-surface-subtle-shadow">
                    <slot />
                </div>
            </div>
        </div>
    </Splitter.Panel>
</template>