<script setup lang="ts">
import { AlertDialog } from "@vuetify/v0";
import { useTheme } from "@/composables";
import { FontAwesome } from "../icons";

const { isLight } = useTheme();
</script>

<template>
    <AlertDialog.Close v-bind="$attrs" 
        class="absolute top-0 right-0 m-3 p-2 bg-subtle-bg-2 rounded-full cursor-pointer transition hover:scale-[1.1] hover:bg-subtle-bg-3 focus:not-active:outline-2 outline-offset-2 outline-accent-300 outline-accent-alpha-50 text-app-text fill-app-text"
        :class="isLight ? 'hover:bg-accent-300' : 'hover:bg-accent-400'">
        <slot>
            <FontAwesome.Xmark class="h-4" />
        </slot>
    </AlertDialog.Close>
</template>