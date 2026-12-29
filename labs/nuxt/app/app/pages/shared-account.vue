<script setup>
const { data: account } = await useAsyncData('account', async () => findSharedAccount());
</script>

<template>
  <AccountScreen v-bind="account" />
</template>
