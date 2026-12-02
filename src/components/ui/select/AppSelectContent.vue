<script setup lang="ts">
import { Select, SelectContentProps } from "@vuetify/v0";
</script>

<template>
    <Select.Content 
        v-bind="$attrs" 
        class="mf-menu-surface p-1 rounded-lg border max-h-[50vh] origin-top bg-accent-selectmenu-bg border-accent-selectmenu-border backdrop-blur-xl" 
        :style="{ minWidth: 'anchor-size(width)' }">

        <slot />
    
    </Select.Content>
</template>