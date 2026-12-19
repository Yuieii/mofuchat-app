<script setup lang="ts">
import { Slider } from "@vuetify/v0";
import { AppTooltip } from "../tooltip";

const emit = defineEmits<{
    (e: "commit"): void;
}>();

const {
    min = 0, max = 100, step = 1,
    gradient = "linear-gradient(to right, #000, #fff)",
    thumbColor = "#fff"
} = defineProps<{
    min?: number,
    max?: number,
    step?: number,
    gradient?: string,
    thumbColor?: string,
}>();

const model = defineModel<number>();
</script>

<template>
    <Slider.Root v-model="model" :min :max :step @end="emit('commit')" class="relative flex items-center mx-3 h-6" v-bind="$attrs">
        <Slider.Track 
            class="relative h-3 w-full rounded-full overflow-hidden border border-gray-100 dark:border-accent-700" 
            :style="{ background: gradient }" />


        <Slider.Thumb 
            class="absolute top-1/2 size-5 rounded-full border-2 cursor-pointer border-white drop-shadow-[0_0_0.1em] drop-shadow-gray-300 dark:drop-shadow-accent-700 -translate-x-1/2 -translate-y-1/2" 
            :style="{ background: thumbColor }">
            <AppTooltip.Root>
                <AppTooltip.Activator>
                    <div class="size-5 -translate-x-0.5 -translate-y-0.5 rounded-full"></div>
                </AppTooltip.Activator>
                <AppTooltip.Content class="-translate-x-0.5 -translate-y-0.5">
                    <span>{{ model }}</span>
                </AppTooltip.Content>
            </AppTooltip.Root>
        </Slider.Thumb>
    </Slider.Root>
</template>