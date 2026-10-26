package device

import (
	"errors"
	"fmt"
)

// Device menyimpan data contoh.
type Device struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("device: not found")

func Find(items []Device, id int) (*Device, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
