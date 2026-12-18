<script setup lang="ts">
import { useTheme } from "@/composables";
import VStack from "../view/VStack.vue";

const { label, footer } = defineProps<{
    label?: string,
    footer?: string,
}>();
</script>

<template>
    <VStack>
        <span v-if="$slots.label || label" class="px-5 py-1.5 text-sm font-black text-app-subtext">
            <slot name="label">{{ label }}</slot>
        </span>
        <VStack class="border-subtle-border-2 rounded-xl divide-y-1 border overflow-clip">
            <slot />
        </VStack>
        <span v-if="$slots.footer || footer" class="px-5 py-1.5 text-sm text-app-text-muted">
            <slot name="footer">{{ footer }}</slot>
        </span>
    </VStack>
</template>