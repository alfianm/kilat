package product

import (
	"errors"
	"fmt"
)

// Product menyimpan data contoh.
type Product struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("product: not found")

func Find(items []Product, id int) (*Product, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
