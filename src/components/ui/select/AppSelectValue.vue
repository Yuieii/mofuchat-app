<script setup lang="ts">
import { Select } from "@vuetify/v0";
</script>

<template>
    <Select.Value 
        v-bind="$attrs" 
        v-slot="slotProps"
        :class="[
            'flex', 'flex-col', 'items-start', 'grow',
            'min-w-0', 'overflow-x-clip', 'shrink!', 'max-w-full',
            'text-nowrap', 'text-ellipsis', 'px-3', 'py-1.5'
        ]">
    
        <slot v-bind="slotProps ?? {}" />
        
    </Select.Value>
</template>