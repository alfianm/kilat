<?php

namespace App\Http\Controllers;

use App\Models\Project;
use Illuminate\Http\Request;

class ProjectController extends Controller
{
    /** Tampilkan daftar Project. */
    public function index(Request $request)
    {
        $items = Project::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('project.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $project = Project::create($data);

        return redirect()->route('project.show', $project)->with('status', "Tersimpan #{$project->id}");
    }
}
