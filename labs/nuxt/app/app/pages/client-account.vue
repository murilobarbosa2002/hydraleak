<script setup>
const { data: account } = await useFetch('/api/safe-account');
</script>

<template>
  <AccountScreen v-if="account" v-bind="account" />
</template>
