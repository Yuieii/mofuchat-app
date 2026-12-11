<script setup lang="ts">
import { type Component, computed, ref } from 'vue';
import { type VerticalAlignment } from './HStack.vue';
import { type HorizontalAlignment } from './VStack.vue';

export type Alignment = 
    | Exclude<VerticalAlignment, "baseline">
    | HorizontalAlignment
    | "topLeading" | "topTrailing"
    | "bottomLeading" | "bottomTrailing";

const props = defineProps<{
    tag?: string | Component,
    alignment?: Alignment
}>();

const { tag, alignment } = props;

const style = ref<Record<string, string>>({});

const classNames = computed(() => { 
    const result: string[] = [];
    const alignment = props.alignment ?? "stretch";
    if (alignment.startsWith("top")) {
        result.push("z-stack-y-top");
        if (alignment === "top") {
            result.push("z-stack-x-center");
        }
    }
    if (alignment.startsWith("bottom")) {
        result.push("z-stack-y-bottom");
        if (alignment === "bottom") {
            result.push("z-stack-x-center");
        }
    }

    if (alignment.toLowerCase().endsWith("leading")) {
        result.push("z-stack-x-left");
        if (alignment === "leading") {
            result.push("z-stack-y-center");
        }
    }
    if (alignment.toLowerCase().endsWith("trailing")) {
        result.push("z-stack-x-right");
        if (alignment === "trailing") {
            result.push("z-stack-y-center");
        }
    }

    if (alignment === "center") {
        result.push("z-stack-x-center", "z-stack-y-center");
    }

    if (alignment === "stretch") {
        result.push("z-stack-x-stretch", "z-stack-y-stretch");
    }

    return result;
});
</script>

<style lang="scss" scoped>
.z-stack {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    width: fit-content;

    & > * {
        grid-area: 1 / 1;
        position: relative;
    }

    &.z-stack-x-left {
        justify-items: start;
    }
    &.z-stack-x-right {
        justify-items: end;
    }
    &.z-stack-y-top {
        align-items: start;
    }
    &.z-stack-y-bottom {
        align-items: end;
    }

    &.z-stack-x-center {
        justify-items: center;
    }
    &.z-stack-y-center {
        justify-items: center;
    }

    &.z-stack-x-stretch {
        justify-items: stretch;
    }
    &.z-stack-y-stretch {
        justify-items: stretch;
    }
}
</style>

<template>
    <component :is="tag ?? 'div'" class="z-stack" :class="classNames" :style>
        <slot />
    </component>
</template>