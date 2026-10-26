package article

import (
	"errors"
	"fmt"
)

// Article menyimpan data contoh.
type Article struct {
	ID   int
	Name string
}

var ErrNotFound = errors.New("article: not found")

func Find(items []Article, id int) (*Article, error) {
	for i := range items {
		if items[i].ID == id {
			return &items[i], nil
		}
	}
	return nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}
