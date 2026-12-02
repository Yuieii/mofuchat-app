<script setup lang="ts">
import { AlertDialog } from "@vuetify/v0";
import { useTheme } from "@/composables";

const { isLight } = useTheme();
</script>

<template>
    <AlertDialog.Description class="block min-w-80" :class="isLight ? 'text-accent-700 fill-accent-700' : 'text-accent-100 fill-accent-100'" v-bind="$attrs">
        <slot />
    </AlertDialog.Description>
</template>