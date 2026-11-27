<script setup lang="ts">
import Badge from './Badge.vue';

</script>

<template>
    <Badge>{{ $t("general.badges.beta").toLocaleUpperCase($i18n.locale) }}</Badge>
</template>