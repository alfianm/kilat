@extends('layouts.app')

@section('content')
<div class="container" data-count="{{ count($items) }}">
    <h1>{{ __('Daftar') }}</h1>
    @if ($items->isEmpty())
        <p class="empty">Belum ada data</p>
    @else
        @foreach ($items as $item)
            <x-card :item="$item">{{ $item->name }}</x-card>
        @endforeach
    @endif
    {!! $items->links() !!}
</div>
<script>
    const total = {{ $items->count() }};
    document.querySelectorAll('[data-confirm]').forEach((el) => {
        el.addEventListener('click', () => console.log(total));
    });
</script>
@endsection
