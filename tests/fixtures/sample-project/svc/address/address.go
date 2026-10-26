package address

import (
	"errors"
	"fmt"
)

// Address menyimpan data contoh.
type Address struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("address: not found")

func Find(items []Address, id int) (*Address, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
