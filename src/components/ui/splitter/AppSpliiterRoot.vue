<script setup lang="ts">
import { Splitter, SplitterRootProps } from "@vuetify/v0";
import { provide, ref } from "vue";
import { Contexts } from "@/context";

const props = defineProps<SplitterRootProps>();

const currentOrientation = ref<"horizontal" | "vertical">("vertical");
provide(Contexts.splitterOrientation, currentOrientation);
</script>

<template>
    <Splitter.Root class="w-full h-full max-w-full max-h-full min-w-0 min-h-0" v-bind="{ ...$attrs, ...props }" v-slot="{ orientation }">
        {{(() => { currentOrientation = orientation; })() }}
        <slot />
    </Splitter.Root>
</template>