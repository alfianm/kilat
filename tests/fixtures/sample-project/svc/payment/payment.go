package payment

import (
	"errors"
	"fmt"
)

// Payment menyimpan data contoh.
type Payment struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("payment: not found")

func Find(items []Payment, id int) (*Payment, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
