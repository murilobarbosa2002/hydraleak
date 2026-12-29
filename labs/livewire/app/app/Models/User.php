<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Model;

class User extends Model
{
    protected $guarded = [];

    protected $casts = ['is_admin' => 'boolean'];

    public static function fictional(): self
    {
        $user = new self([
            'id' => 7,
            'name' => 'Ana Exemplo',
            'email' => 'ana@loja.exemplo',
            'document' => '529.982.247-25',
            'password' => '$2y$12$KzOTNyrnp2V2ZiIpxTLHreZzhwCizqA.YeIuDy0Nm7f/dWABlQXoS',
            'remember_token' => 'token-ficticio-do-lab-do-livewire',
            'is_admin' => false,
        ]);
        $user->exists = true;

        return $user;
    }
}
