<script setup lang="ts">
import { Select, SelectContentProps } from "@vuetify/v0";
import { useTheme } from "@/composables";

const { isLight } = useTheme();

// const {  } = defineProps<SelectContentProps>();
</script>

<template>
    <Select.Content 
        v-bind="$attrs" 
        class="mf-menu-surface p-1 rounded-lg border max-h-[50vh] origin-top bg-accent-alpha-70 backdrop-blur-xl" 
        :class="isLight ? 'bg-accent-0 border-accent-500' : 'bg-accent-750 border-accent-400'"
        :style="{ minWidth: 'anchor-size(width)' }">

        <slot />
    
    </Select.Content>
</template>