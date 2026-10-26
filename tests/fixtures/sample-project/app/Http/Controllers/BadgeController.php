<?php

namespace App\Http\Controllers;

use App\Models\Badge;
use Illuminate\Http\Request;

class BadgeController extends Controller
{
    /** Tampilkan daftar Badge. */
    public function index(Request $request)
    {
        $items = Badge::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('badge.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $badge = Badge::create($data);

        return redirect()->route('badge.show', $badge)->with('status', "Tersimpan #{$badge->id}");
    }
}
