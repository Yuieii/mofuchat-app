<script setup lang="ts">
import { Select } from "@vuetify/v0";
import CommonInputContainer from "../widgets/CommonInputContainer.vue";
import HStack from "../view/HStack.vue";
</script>

<template>
    <Select.Activator v-bind="$attrs" class="flex max-w-full min-w-0">
        <CommonInputContainer class="max-w-full grow!">
            <HStack alignment="center" class="justify-between max-w-full">
                <slot />        
            </HStack>
        </CommonInputContainer>
    </Select.Activator>
</template>