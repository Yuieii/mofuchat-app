<script setup lang="ts">
import { Select, SelectItemProps } from '@vuetify/v0';
import { useTheme } from '../../../composables';

const { isLight } = useTheme();

const { value } = defineProps<SelectItemProps>();
</script>

<template>
    <Select.Item 
        v-bind="$attrs" 
        v-slot="{ isSelected, isHighlighted }"
        :value>

        <div 
            class="px-3 py-2 rounded-md text-sm leading-[1] cursor-pointer transition duration-100"
            :class="[
                isHighlighted ? 'bg-accent-600 text-white' :
                    isLight ? 'text-accent-700 hover:bg-accent-500 hover:bg-accent-alpha-30' : 'text-accent-300 hover:bg-[#fff1]'
            ]">
            <slot />
        </div>
    
    </Select.Item>
</template>