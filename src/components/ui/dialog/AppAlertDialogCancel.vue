<script setup lang="ts">
import { AlertDialog } from '@vuetify/v0';
import { useTheme } from '../../../composables';

const { isLight } = useTheme();
</script>

<template>
    <AlertDialog.Cancel v-bind="$attrs" 
        class="grow px-5 py-3 align-center transition duration-200 active:bg-#[0002] cursor-pointer"
        :class="isLight ? 'text-accent-700 hover:bg-[#0001]' : 'text-accent-100 hover:bg-[#fff1]'">
        <slot />
    </AlertDialog.Cancel>
</template>