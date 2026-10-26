<?php

namespace App\Http\Controllers;

use App\Models\Student;
use Illuminate\Http\Request;

class StudentController extends Controller
{
    /** Tampilkan daftar Student. */
    public function index(Request $request)
    {
        $items = Student::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('student.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $student = Student::create($data);

        return redirect()->route('student.show', $student)->with('status', "Tersimpan #{$student->id}");
    }
}
