package cart

import (
	"errors"
	"fmt"
)

// Cart menyimpan data contoh.
type Cart struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("cart: not found")

func Find(items []Cart, id int) (*Cart, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
