<?php

use App\Models\User;
use Illuminate\Support\Facades\Route;
use Inertia\Inertia;

Route::get('/conta', function () {
    return Inertia::render('Account', [
        'user' => User::fictional(),
        'orders' => [
            [
                'id' => 104,
                'total' => 149.9,
                'note' => 'Entrega "expressa" & troca d\'água <manhã>',
                'customer' => User::fictional(),
            ],
        ],
    ]);
});

Route::get('/conta-segura', function () {
    return Inertia::render('Account', [
        'user' => User::fictional()->only('name'),
        'orders' => [
            [
                'id' => 104,
                'total' => 149.9,
                'note' => 'Entrega "expressa" & troca d\'água <manhã>',
            ],
        ],
    ]);
});
