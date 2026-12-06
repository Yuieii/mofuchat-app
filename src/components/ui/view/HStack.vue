<script setup lang="ts">
import { type Component, computed } from 'vue';

export type VerticalAlignment = "top" | "center" | "bottom" | "stretch" | "baseline";

const { tag, alignment, spacing, grow } = defineProps<{
    tag?: string | Component,
    alignment?: VerticalAlignment,
    /** The spacing between elements. */
    spacing?: number,
    grow?: boolean,
}>();

const alignItemsClass = computed(() => {
    switch (alignment ?? "stretch") {
        case "top":
            return "items-start";
        case "center":
            return "items-center";
        case "bottom":
            return "items-end";
        case "stretch":
            return "items-stretch";
        case "baseline":
            return "items-baseline";
    }
});

const gapStyle = computed(() => { 
    if (typeof spacing === "undefined") return {};
    return { gap: `calc(var(--spacing) * ${spacing})` };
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
    <component :is="tag ?? 'div'" class="shrink-0 flex flex-row" :class="[growClass, alignItemsClass]" :style="gapStyle">
        <slot />
    </component>
</template>