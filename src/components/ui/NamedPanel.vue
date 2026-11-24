<script setup lang="ts">
import { useTheme } from '../../composables';

const { heading } = defineProps < {
    heading: string
}>();

const { isLight } = useTheme();
</script>

<template>
    <div class="flex flex-col max-h-full h-full">
        <div class="flex flex-row justify-between items-center shrink-0 rounded-t-lg backdrop-blur-xl z-1 border-b-1 border-b-[#0003]"
            :class="isLight ? 'bg-white' : 'bg-accent-600'">
            <span class="text-accent-400 dark:text-accent-200 text-sm px-3 py-2">{{ heading ?? "" }}</span>
            <div class="text-accent-400 dark:text-accent-200 text-sm px-3 py-2">
                <slot name="toolbar" />
            </div>
        </div>
        <div class="grow overflow-x-hidden overflow-y-auto overscroll-contain min-h-0">
            <div class="flex flex-col min-h-0 h-full">
                <slot />
            </div>
        </div>
    </div>
</template>