<?php

namespace App\Http\Controllers;

use App\Models\Invoice;
use Illuminate\Http\Request;

class InvoiceController extends Controller
{
    /** Tampilkan daftar Invoice. */
    public function index(Request $request)
    {
        $items = Invoice::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('invoice.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $invoice = Invoice::create($data);

        return redirect()->route('invoice.show', $invoice)->with('status', "Tersimpan #{$invoice->id}");
    }
}
