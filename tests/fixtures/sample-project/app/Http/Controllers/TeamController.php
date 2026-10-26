<?php

namespace App\Http\Controllers;

use App\Models\Team;
use Illuminate\Http\Request;

class TeamController extends Controller
{
    /** Tampilkan daftar Team. */
    public function index(Request $request)
    {
        $items = Team::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('team.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $team = Team::create($data);

        return redirect()->route('team.show', $team)->with('status', "Tersimpan #{$team->id}");
    }
}
