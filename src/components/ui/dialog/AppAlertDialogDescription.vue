<script setup lang="ts">
import { AlertDialog } from "@vuetify/v0";
</script>

<template>
    <AlertDialog.Description class="block text-app-text fill-app-text" v-bind="$attrs">
        <slot />
    </AlertDialog.Description>
</template>