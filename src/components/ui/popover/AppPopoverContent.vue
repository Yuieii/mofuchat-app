<script setup lang="ts">
import { Popover, PopoverContentProps } from "@vuetify/v0";
import { popoverCommonStyles } from "../menu/styles";

const props = defineProps<PopoverContentProps>();
const classes = [...popoverCommonStyles];
</script>

<template>
    <Popover.Content :class="classes" v-bind="{ ...$attrs, ...props }">
        <slot />
    </Popover.Content>
</template>