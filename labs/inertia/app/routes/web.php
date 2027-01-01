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
                'customer' => User::fictional()->fill(['is_admin' => true]),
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

Route::get('/conta-adiada', function () {
    return Inertia::render('Account', [
        'user' => User::fictional()->only('name'),
        'orders' => Inertia::defer(fn () => [
            [
                'id' => 104,
                'total' => 149.9,
                'customer' => User::fictional(),
            ],
        ]),
        'stats' => Inertia::defer(fn () => ['total' => 3], 'password'),
        'seller' => Inertia::optional(fn () => User::fictional()),
    ]);
});

Route::get('/conta-aninhada', function () {
    return Inertia::render('Account', [
        'user' => User::fictional()->only('name'),
        'auth' => [
            'level' => 2,
            'notes' => Inertia::defer(fn () => [['customer' => User::fictional()]]),
        ],
    ]);
});

Route::get('/conta-com-falha', function () {
    request()->headers->set('X-Inertia-Partial-Component', 'Account');

    return Inertia::render('Account', [
        'user' => User::fictional()->only('name'),
        'orders' => Inertia::defer(fn () => throw new RuntimeException('falha de propósito'), rescue: true),
    ]);
});
