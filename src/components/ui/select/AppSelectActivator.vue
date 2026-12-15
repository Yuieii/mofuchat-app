<script setup lang="ts">
import { Select } from "@vuetify/v0";
import CommonInputContainer from "../widgets/CommonInputContainer.vue";
import HStack from "../view/HStack.vue";
</script>

<template>
    <Select.Activator v-bind="$attrs">
        <CommonInputContainer>
            <HStack alignment="center" class="justify-between">
                <slot />        
            </HStack>
        </CommonInputContainer>
    </Select.Activator>
</template>