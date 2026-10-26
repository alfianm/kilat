<?php

namespace App\Http\Controllers;

use App\Models\Ticket;
use Illuminate\Http\Request;

class TicketController extends Controller
{
    /** Tampilkan daftar Ticket. */
    public function index(Request $request)
    {
        $items = Ticket::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('ticket.index', ['items' => $items]);
    }

    public function store(Request $request)
    {
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        $ticket = Ticket::create($data);

        return redirect()->route('ticket.show', $ticket)->with('status', "Tersimpan #{$ticket->id}");
    }
}
