// Package database lê e escreve metadados do OpenDPP no PostgreSQL.
// Nunca armazena dados de backup, apenas catálogo.
package database

import (
	"context"
	"database/sql"
	"errors"
	"fmt"
	"time"

	_ "github.com/lib/pq"
)

// Store encapsula o pool de conexões PostgreSQL.
type Store struct {
	DB *sql.DB
}

// New cria um novo Store a partir de uma string de conexão PostgreSQL.
func New(dsn string) (*Store, error) {
	db, err := sql.Open("postgres", dsn)
	if err != nil {
		return nil, fmt.Errorf("cannot open database: %w", err)
	}
	db.SetMaxOpenConns(8)
	db.SetMaxIdleConns(4)
	db.SetConnMaxLifetime(5 * time.Minute)
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	if err := db.PingContext(ctx); err != nil {
		return nil, fmt.Errorf("cannot ping database: %w", err)
	}
	return &Store{DB: db}, nil
}

// Close fecha o pool de conexões.
func (s *Store) Close() error {
	return s.DB.Close()
}

// Ready verifica se o banco está acessível e as tabelas essenciais existem.
func (s *Store) Ready(ctx context.Context) error {
	const query = `
SELECT 1 FROM backup_repository LIMIT 1
SELECT 1 FROM backup_policy LIMIT 1
SELECT 1 FROM recovery_point LIMIT 1`
	_, err := s.DB.ExecContext(ctx, query)
	return err
}

// VarErrNotFound é retornado quando um recurso não existe.
var ErrNotFound = errors.New("resource not found")

// ErrForbidden é retornado quando a operação não é autorizada.
var ErrForbidden = errors.New("access denied")