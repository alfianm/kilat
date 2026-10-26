<?php

namespace App\Http\Controllers;

use App\Models\Payment;
use Illuminate\Http\Request;

class PaymentController extends Controller
{
    /** Tampilkan daftar Payment. */
    public function index(Request $request)
    {
        $items = Payment::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('payment.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $payment = Payment::create($data);

        return redirect()->route('payment.show', $payment)->with('status', "Tersimpan #{$payment->id}");
    }
}
