<script setup lang="ts">
import type { Component } from 'vue';
import type { IconVariant } from '../icons';
import { useTheme } from '../../../composables';

const { isLight } = useTheme();

const { icon, label, variant } = defineProps<{
    icon?: Component,
    variant?: IconVariant,
    label?: string
}>();
</script>

<template>
    <div class="@container-[inline-size] flex flex-row px-5 py-3 gap-1 items-center justify-between bg-accent-alpha-40"
        :class="isLight ? 'bg-accent-100 border-accent-200' : 'bg-accent-400 border-accent-500'">
        <div class="flex flex-row items-center gap-2 min-w-[40cqi]"
            :class="isLight ? 'text-accent-600 fill-accent-600' : 'text-accent-100 fill-accent-100'">
            <slot name="icon">
                <component v-if="icon" :is="icon" class="h-6" :variant />
            </slot>
            <slot name="label">
                <span v-if="label">{{ label }}</span>
            </slot>
        </div>
        <slot />
    </div>
</template>