<?php

use Illuminate\Foundation\Application;

return Application::configure(basePath: dirname(__DIR__))
    ->withRouting(using: fn () => require base_path('routes/web.php'))
    ->withMiddleware()
    ->withExceptions()
    ->create();
