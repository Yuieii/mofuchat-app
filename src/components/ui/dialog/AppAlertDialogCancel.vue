<script setup lang="ts">
import { AlertDialog, AlertDialogCancelProps } from "@vuetify/v0";
import { useTheme } from "@/composables";

const { disabled } = defineProps<AlertDialogCancelProps>();

const { isLight } = useTheme();
</script>

<template>
    <AlertDialog.Cancel v-bind="$attrs" 
        :disabled
        class="grow shrink-0 basis-1 px-5 py-3 align-center transition duration-200 active:bg-#[0002] enabled:cursor-pointer outline-none disabled:opacity-50 text-app-text fill-app-text"
        :class="isLight ? 'enabled:hover:bg-[#0001]' : 'enabled:hover:bg-[#fff1]'">
        <slot />
    </AlertDialog.Cancel>
</template>