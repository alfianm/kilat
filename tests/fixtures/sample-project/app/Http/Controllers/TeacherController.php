<?php

namespace App\Http\Controllers;

use App\Models\Teacher;
use Illuminate\Http\Request;

class TeacherController extends Controller
{
    /** Tampilkan daftar Teacher. */
    public function index(Request $request)
    {
        $items = Teacher::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('teacher.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $teacher = Teacher::create($data);

        return redirect()->route('teacher.show', $teacher)->with('status', "Tersimpan #{$teacher->id}");
    }
}
