<script setup lang="ts">
import { AlertDialog } from "@vuetify/v0";
import { useTheme } from "@/composables";
import { FontAwesome } from "../icons";

const { isLight } = useTheme();
</script>

<template>
    <AlertDialog.Close v-bind="$attrs" 
        class="absolute top-0 right-0 m-3 p-2 bg-accent-500 bg-accent-alpha-30 rounded-full cursor-pointer transition hover:scale-[1.1] hover:bg-accent-alpha-30 focus:not-active:outline-2 outline-offset-2 outline-accent-300 outline-accent-alpha-50"
        :class="isLight ? 'text-accent-700 fill-accent-700 hover:bg-accent-300' : 'text-accent-100 fill-accent-100 hover:bg-accent-400'">
        <slot>
            <FontAwesome.Xmark class="h-4" />
        </slot>
    </AlertDialog.Close>
</template>