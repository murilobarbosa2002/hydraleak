<?php

use App\Models\User;
use Illuminate\Support\Facades\Route;

Route::view('/conta', 'page', ['component' => 'leaky-account', 'parameters' => []]);

Route::view('/conta-embrulhada', 'page', ['component' => 'wrapped-account', 'parameters' => []]);

Route::view('/conta-com-slot', 'page', ['component' => 'account-in-a-slot', 'parameters' => []]);

Route::view('/conta-segura', 'page', ['component' => 'safe-account', 'parameters' => []]);

Route::view('/conta-tardia', 'page', [
    'component' => 'lazy-orders',
    'parameters' => ['customer' => User::fictional()->toArray(), 'lazy' => true],
]);

Route::view('/conta-tardia-segura', 'page', [
    'component' => 'lazy-orders',
    'parameters' => ['customer' => User::fictional()->only('name'), 'lazy' => true],
]);
