<script setup lang="ts">
import { useTheme } from "@/composables";
import VStack from "../view/VStack.vue";

const { isLight } = useTheme();

const { label, footer } = defineProps<{
    label?: string,
    footer?: string,
}>();
</script>

<template>
    <VStack>
        <span v-if="$slots.label || label" class="px-5 py-1.5 text-sm font-black" :class="isLight ? 'text-accent-600' : 'text-accent-300'">
            <slot name="label">{{ label }}</slot>
        </span>
        <VStack class="bg-accent-alpha-50 rounded-xl divide-y-1 border overflow-clip"
            :class="isLight ? 'border-accent-200' : 'border-accent-500'">
            <slot />
        </VStack>
        <span v-if="$slots.footer || footer" class="px-5 py-1.5 text-sm opacity-80" :class="isLight ? 'text-accent-600' : 'text-accent-300'">
            <slot name="footer">{{ footer }}</slot>
        </span>
    </VStack>
</template>