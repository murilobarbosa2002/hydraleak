<?php

namespace App\Providers;

use Illuminate\Support\ServiceProvider;
use Illuminate\Support\Str;

class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        $count = 0;
        Str::createRandomStringsUsing(function (int $length) use (&$count): string {
            $count++;

            return substr(str_pad("lab{$count}", $length, 'x'), 0, $length);
        });
    }
}
