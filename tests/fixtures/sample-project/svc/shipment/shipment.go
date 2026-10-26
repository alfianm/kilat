package shipment

import (
	"errors"
	"fmt"
)

// Shipment menyimpan data contoh.
type Shipment struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("shipment: not found")

func Find(items []Shipment, id int) (*Shipment, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
