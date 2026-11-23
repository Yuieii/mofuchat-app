<script setup lang="ts">
import { Select } from '@vuetify/v0';
import { useTheme } from '../../../composables';

const { isLight } = useTheme();
</script>

<template>
    <Select.Activator 
        v-bind="$attrs" 
        class="flex flex-row items-center justify-between w-full min-w-0 max-w-full rounded-lg border text-sm leading-[1] bg-accent-alpha-70 backdrop-blur-xl"
        :class="isLight ? 'bg-accent-0 text-accent-700 border-accent-500' : 'bg-accent-750 text-accent-300 border-accent-400'">
    
        <slot />

    </Select.Activator>
</template>