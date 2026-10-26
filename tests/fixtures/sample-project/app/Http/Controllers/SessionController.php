<?php

namespace App\Http\Controllers;

use App\Models\Session;
use Illuminate\Http\Request;

class SessionController extends Controller
{
    /** Tampilkan daftar Session. */
    public function index(Request $request)
    {
        $items = Session::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('session.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $session = Session::create($data);

        return redirect()->route('session.show', $session)->with('status', "Tersimpan #{$session->id}");
    }
}
