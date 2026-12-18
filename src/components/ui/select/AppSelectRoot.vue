<script setup lang="ts">
import { PopoverAdapter, Select } from '@vuetify/v0';
import { ref } from 'vue';

const adapter: PopoverAdapter = {
    setup(context) {
        /**
         * position: fixed; margin: unset; position-area: bottom; position-anchor: --v-0; min-width: anchor-size(width);
         */
        return ref({
            "position-area": "bottom span-left",
            margin: "unset",
            position: "fixed",
            "position-anchor": context.anchorName,
        });
    },
};
</script>

<template>
    <Select.Root :adapter v-bind="$attrs" class="max-w-full">
        <slot />
    </Select.Root>
</template>