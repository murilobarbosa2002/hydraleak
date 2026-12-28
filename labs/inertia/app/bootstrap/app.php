<?php

use App\Http\Middleware\HandleInertiaRequests;
use Illuminate\Foundation\Application;
use Illuminate\Support\Facades\Route;

return Application::configure(basePath: dirname(__DIR__))
    ->withRouting(using: function (): void {
        Route::middleware(HandleInertiaRequests::class)->group(base_path('routes/web.php'));
    })
    ->withMiddleware()
    ->withExceptions()
    ->create();
