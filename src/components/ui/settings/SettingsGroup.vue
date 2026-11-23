<script setup lang="ts">
import { useTheme } from '../../../composables';

const { isLight } = useTheme();

const { label, footer } = defineProps<{
    label?: string,
    footer?: string,
}>();
</script>

<template>
    <div class="flex flex-col">
        <span v-if="label" class="px-5 py-1.5 text-sm font-black" :class="isLight ? 'text-accent-600' : 'text-accent-300'">{{ label }}</span>
        <div class="flex flex-col bg-accent-alpha-50 rounded-xl divide-y-1 border overflow-hidden"
            :class="isLight ? 'border-accent-200' : 'border-accent-500'">
            <slot />
        </div>
        <span v-if="footer" class="px-5 py-1.5 text-sm opacity-80" :class="isLight ? 'text-accent-600' : 'text-accent-300'">{{ footer }}</span>
    </div>
</template>