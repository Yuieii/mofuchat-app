<script setup lang="ts">
import type { Component } from "vue";
import type { IconVariant } from "../icons";
import { useTheme } from "@/composables";
import HStack from "../view/HStack.vue";
import Spacer from "../view/Spacer.vue";
import VStack from "../view/VStack.vue";
import SettingsItemContainer from "./SettingsItemContainer.vue";

const { isLight } = useTheme();

const { icon, label, variant } = defineProps<{
    icon?: Component,
    variant?: IconVariant,
    label?: string
}>();
</script>

<template>
    <SettingsItemContainer>    
        <div class="grow shrink-100! min-w-2/5 max-w-7/10"
            :class="isLight ? 'text-accent-600 fill-accent-600' : 'text-accent-100 fill-accent-100'">
            <HStack alignment="center" :spacing="2" class="px-5 py-3">
                <slot name="icon">
                    <component v-if="icon" :is="icon" class="h-6" :variant />
                </slot>
                <slot name="label">
                    <span v-if="label">{{ label }}</span>
                </slot>
            </HStack>
        </div>

        <VStack grow class="min-w-0 shrink! grow-100!">
            <VStack alignment="trailing" grow class="shrink! h-full max-w-full min-w-0"> 
                <HStack alignment="center" class="w-full h-full min-w-0">
                    <Spacer />
                    <slot />
                </HStack>
            </VStack>
        </VStack>
    </SettingsItemContainer>
</template>