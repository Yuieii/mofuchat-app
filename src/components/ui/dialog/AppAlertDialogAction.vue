<script setup lang="ts">
import { AlertDialog } from "@vuetify/v0";
import { useTheme } from "@/composables";

const { isLight } = useTheme();
</script>

<template>
    <AlertDialog.Action v-bind="$attrs" 
        class="grow shrink-0 basis-1 px-5 py-3 align-center text-rose-600 transition duration-200 active:bg-rose-300 cursor-pointer"
        :class="isLight ? 'bg-rose-100 hover:bg-rose-200' : 'bg-[#ec003f22] hover:bg-[#ec003f88] hover:text-rose-200'">
        <slot />
    </AlertDialog.Action>
</template>