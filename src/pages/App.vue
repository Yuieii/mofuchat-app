<script setup lang="ts">
import { useConfig } from "@/stores/config.ts";
import "@/assets/scss/style.scss";
import { useWindowStyling } from "@/composables";
import ContainerFrame from "@/components/ContainerFrame.vue";
import ErrorPage from "./ErrorPage.vue";

const { loaded } = useConfig();
</script>

<template>
    <ContainerFrame>
        <RouterView v-slot="{ Component }">
            <component v-if="Component" :is="Component" />
            <ErrorPage v-else />
        </RouterView>
    </ContainerFrame>
</template>