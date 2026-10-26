package coupon

import (
	"errors"
	"fmt"
)

// Coupon menyimpan data contoh.
type Coupon struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("coupon: not found")

func Find(items []Coupon, id int) (*Coupon, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
