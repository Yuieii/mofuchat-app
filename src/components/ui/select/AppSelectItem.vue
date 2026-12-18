<script setup lang="ts">
import { Select, SelectItemProps } from "@vuetify/v0";

const { value } = defineProps<SelectItemProps>();
</script>

<template>
    <Select.Item 
        v-bind="$attrs" 
        v-slot="{ isSelected, isHighlighted }"
        :value>

        <div 
            :class="[
                'px-3', 'py-2', 'rounded-md', 'text-sm', 'leading-[1]', 'cursor-pointer', 'transition', 'duration-100',
                isHighlighted ? 'bg-accent-selectmenu-item-highlight-bg text-accent-selectmenu-item-highlight-text' : 'text-accent-selectmenu-item-text hover:bg-accent-selectmenu-item-hover-bg'
            ]">
            <slot />
        </div>
    
    </Select.Item>
</template>