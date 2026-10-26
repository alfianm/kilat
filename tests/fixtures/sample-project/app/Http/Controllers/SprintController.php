<?php

namespace App\Http\Controllers;

use App\Models\Sprint;
use Illuminate\Http\Request;

class SprintController extends Controller
{
    /** Tampilkan daftar Sprint. */
    public function index(Request $request)
    {
        $items = Sprint::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('sprint.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $sprint = Sprint::create($data);

        return redirect()->route('sprint.show', $sprint)->with('status', "Tersimpan #{$sprint->id}");
    }
}
