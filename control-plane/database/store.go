// Package database lê e escreve metadados do OpenDPP no PostgreSQL.
// Nunca armazena dados de backup, apenas catálogo.
package database

import (
	"context"
	"fmt"
	"time"

	"github.com/jackc/pgx/v5/pgxpool"
)

// Store encapsula o pool de conexões PostgreSQL.
type Store struct {
	Pool *pgxpool.Pool
}

// New cria um novo Store a partir de uma string de conexão PostgreSQL.
func New(dsn string) (*Store, error) {
	config, err := pgxpool.ParseConfig(dsn)
	if err != nil {
		return nil, fmt.Errorf("cannot parse database configuration: %w", err)
	}
	config.MaxConns = 8
	config.MinConns = 2
	config.MaxConnLifetime = 5 * time.Minute
	config.MaxConnIdleTime = 2 * time.Minute

	pool, err := pgxpool.NewWithConfig(context.Background(), config)
	if err != nil {
		return nil, fmt.Errorf("cannot create database pool: %w", err)
	}

	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	if err := pool.Ping(ctx); err != nil {
		return nil, fmt.Errorf("cannot ping database: %w", err)
	}
	return &Store{Pool: pool}, nil
}

// Close fecha o pool de conexões.
func (s *Store) Close() {
	s.Pool.Close()
}

// Ready verifica se o banco está acessível e as tabelas essenciais existem.
func (s *Store) Ready(ctx context.Context) error {
	_, err := s.Pool.Exec(ctx, `SELECT 1 FROM backup_repository LIMIT 1`)
	return err
}

