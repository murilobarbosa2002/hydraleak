<script setup>
defineProps({ user: Object, orders: Array });
</script>

<template>
  <main>
    <h1>{{ user.name }}</h1>
    <ul>
      <li v-for="order in orders" :key="order.id">{{ order.note }}</li>
    </ul>
  </main>
</template>
