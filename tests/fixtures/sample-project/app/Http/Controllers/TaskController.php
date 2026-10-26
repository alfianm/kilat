<?php

namespace App\Http\Controllers;

use App\Models\Task;
use Illuminate\Http\Request;

class TaskController extends Controller
{
    /** Tampilkan daftar Task. */
    public function index(Request $request)
    {
        $items = Task::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('task.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $task = Task::create($data);

        return redirect()->route('task.show', $task)->with('status', "Tersimpan #{$task->id}");
    }
}
