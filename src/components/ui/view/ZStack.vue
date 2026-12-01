<script setup lang="ts">
import { type Component, computed, onMounted, ref, useTemplateRef } from 'vue';
import { VerticalAlignment } from './HStack.vue';
import { HorizontalAlignment } from './VStack.vue';

export type Alignment = 
    | Exclude<VerticalAlignment, "stretch" | "baseline">
    | Exclude<HorizontalAlignment, "stretch">
    | "topLeading" | "topTrailing"
    | "bottomLeading" | "bottomTrailing";

const { tag, alignment } = defineProps<{
    tag?: string | Component,
    alignment: Alignment
}>();

const wrapper = useTemplateRef<HTMLElement>("el");

const style = ref<Record<string, string>>({});

const classNames = computed(() => { 
    const result: string[] = [];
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

    return result;
});

function updateBoundingBox() {
    const element = wrapper.value;
    if (!element) return;

    requestAnimationFrame(updateBoundingBox);

    let width = 0;
    let height = 0;

    for (const child of element.childNodes) {
        const rect = (() => { 
            if (child instanceof Element) {
                return child.getBoundingClientRect();
            } else {
                const range = document.createRange();
                range.selectNode(child);
                return range.getBoundingClientRect();
            }
        })();
        
        width = Math.max(width, rect.width);
        height = Math.max(height, rect.height);
    }

    style.value = {
        height: `${height}px`,
        width: `${width}px`,
    };
}

onMounted(() => updateBoundingBox());
</script>

<style lang="scss" scoped>
.z-stack {
    position: relative;

    & > * {
        position: absolute;
        transform: translateX(var(--mofu-z-stack-child-tx, 0%)) translateY(var(--mofu-z-stack-child-ty, 0%));
    }

    &.z-stack-x-left > * {
        left: 0;
    }
    &.z-stack-x-right > * {
        right: 0;
    }
    &.z-stack-y-top > * {
        top: 0;
    }
    &.z-stack-y-bottom > * {
        bottom: 0;
    }

    &.z-stack-x-center > * {
        --mofu-z-stack-child-tx: -50%;
        left: 50%;
    }
    &.z-stack-y-center > * {
        --mofu-z-stack-child-ty: -50%;
        top: 50%;
    }
}
</style>

<template>
    <component :is="tag ?? 'div'" ref="el" class="z-stack" :class="classNames" :style>
        <slot />
    </component>
</template>