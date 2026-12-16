<script setup lang="ts">
import { FontAwesome } from "../icons/index.ts";
import HStack from "../view/HStack.vue";
import Badge from "./Badge.vue";

</script>

<template>
    <Badge>
        <HStack :spacing="1">
            <FontAwesome.Code class="w-4 -m-0.5" />
        </HStack>
    </Badge>
</template>