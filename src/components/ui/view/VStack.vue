<script setup lang="ts">
import { type Component, computed } from 'vue';

export type HorizontalAlignment = "leading" | "center" | "trailing" | "stretch";

const { tag, alignment, spacing, grow } = defineProps<{
    tag?: string | Component,
    alignment?: HorizontalAlignment,
    spacing?: number,
    grow?: boolean
}>();

const alignItemsClass = computed(() => {
    switch (alignment ?? "stretch") {
        case "leading":
            return "items-start";
        case "center":
            return "items-center";
        case "trailing":
            return "items-end";
        case "stretch":
            return "items-stretch";
    }
});

const gapClass = computed(() => { 
    if (typeof spacing === "undefined") return;
    return `gap-${spacing}`;
});

const growClass = computed(() => { 
    if (typeof grow === "boolean" && grow) {
        return "grow"
    } else {
        return "grow-0"
    }
});
</script>

<template>
    <component :is="tag ?? 'div'" class="shrink-0 flex flex-col" :class="[growClass, alignItemsClass, gapClass]">
        <slot />
    </component>
</template>