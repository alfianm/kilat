<?php

namespace App\Http\Controllers;

use App\Models\Report;
use Illuminate\Http\Request;

class ReportController extends Controller
{
    /** Tampilkan daftar Report. */
    public function index(Request $request)
    {
        $items = Report::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('report.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $report = Report::create($data);

        return redirect()->route('report.show', $report)->with('status', "Tersimpan #{$report->id}");
    }
}
