<?php

namespace App\Http\Controllers;

use App\Models\User;
use Illuminate\Http\Request;

class UserController extends Controller
{
    /** Tampilkan daftar User. */
    public function index(Request $request)
    {
        $items = User::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('user.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $user = User::create($data);

        return redirect()->route('user.show', $user)->with('status', "Tersimpan #{$user->id}");
    }
}
