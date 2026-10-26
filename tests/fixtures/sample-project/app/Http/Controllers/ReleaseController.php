<?php

namespace App\Http\Controllers;

use App\Models\Release;
use Illuminate\Http\Request;

class ReleaseController extends Controller
{
    /** Tampilkan daftar Release. */
    public function index(Request $request)
    {
        $items = Release::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('release.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $release = Release::create($data);

        return redirect()->route('release.show', $release)->with('status', "Tersimpan #{$release->id}");
    }
}
