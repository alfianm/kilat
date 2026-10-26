@extends('layouts.app')

@section('content')
<div class="container mx-auto">
    <h1 class="text-2xl">{{ __('Shipment list') }}</h1>
    @foreach ($items as $item)
        <x-card :item="$item" wire:key="item-{{ $item->id }}">
            {{ $item->name }}
        </x-card>
    @endforeach
    {{ $items->links() }}
</div>
<script>
    document.querySelectorAll('[data-confirm]').forEach((el) => {
        el.addEventListener('click', (e) => { if (!confirm(el.dataset.confirm)) e.preventDefault(); });
    });
</script>
@endsection
