<script setup lang="ts">
import { useConfig } from "@/stores/config.ts";
import "@/assets/scss/style.scss";
import ContainerFrame from "@/components/ContainerFrame.vue";
import ErrorPage from "./ErrorPage.vue";

useConfig();
</script>

<template>
    <ContainerFrame>
        <RouterView v-slot="{ Component }">
            <component v-if="Component" :is="Component" />
            <ErrorPage v-else />
        </RouterView>
    </ContainerFrame>
</template>