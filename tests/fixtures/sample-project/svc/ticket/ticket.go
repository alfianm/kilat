package ticket

import (
	"errors"
	"fmt"
)

// Ticket menyimpan data contoh.
type Ticket struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("ticket: not found")

func Find(items []Ticket, id int) (*Ticket, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
