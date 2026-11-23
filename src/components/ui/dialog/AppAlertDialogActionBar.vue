<script setup lang="ts">
import { AlertDialog } from '@vuetify/v0';
import { useTheme } from '../../../composables';

const { isLight } = useTheme();
</script>

<template>
    <div class="flex flex-row justify-stretch border-t-1" :class="isLight ? 'border-accent-100' : 'border-accent-100 border-accent-alpha-20'">
        <slot />
    </div>
</template>