<script setup lang="ts">
import { Slider, SliderRootProps } from "@vuetify/v0";
import { AppTooltip } from "../tooltip";

const { min, max } = defineProps<SliderRootProps>();
const modelValue = defineModel<number>();
</script>

<template>
    <Slider.Root class="relative flex items-center my-1 h-4" :min :max :step v-model="modelValue" v-bind="$attrs">
        <Slider.Track class="relative h-2 w-full rounded-full overflow-clip bg-subtle-bg-1 border border-subtle-border-1">
            <Slider.Range class="absolute h-2 bg-accent-500 outline-1 outline-accent-500" />
        </Slider.Track>
        <Slider.Thumb class="absolute top-1/2 size-4 rounded-full bg-accent-500 -translate-x-1/2 -translate-y-1/2 cursor-pointer focus:outline-2 outline-offset-2 outline-accent-500 outline-accent-alpha-50">
            <AppTooltip.Root>
                <AppTooltip.Activator>
                    <div class="size-8 -translate-x-1/4 -translate-y-1/4 rounded-full"></div>
                </AppTooltip.Activator>
                <AppTooltip.Content class="-translate-x-2 -translate-y-4">
                    <span>{{ modelValue }}</span>
                </AppTooltip.Content>
            </AppTooltip.Root>
        </Slider.Thumb>
    </Slider.Root>
</template>