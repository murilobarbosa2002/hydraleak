<script setup>
const { data: account } = await useFetch('/api/safe-account');
</script>

<template>
  <AccountScreen v-bind="account" />
</template>
