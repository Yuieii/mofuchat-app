<script setup lang="ts">
import { Select } from "@vuetify/v0";
</script>

<template>
    <Select.Activator 
        v-bind="$attrs" 
        class="flex flex-row items-center justify-between min-w-0 max-w-full rounded-lg border text-sm leading-[1] text-accent-selectmenu-text border-accent-selectmenu-border bg-accent-selectmenu-bg backdrop-blur-xl">
        <slot />
    </Select.Activator>
</template>