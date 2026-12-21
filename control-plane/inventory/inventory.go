// Package inventory fornece integração com Incus para listar instâncias e snapshots.
package inventory

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"time"
)

// Instance representa uma instância no Incus (VM ou Container).
type Instance struct {
	ID          string    `json:"id"`
	Name        string    `json:"name"`
	Type        string    `json:"type"`        // container ou virtual-machine
	Status      string    `json:"status"`      // Running, Stopped, Frozen, etc.
	Project     string    `json:"project"`
	CreatedAt   time.Time `json:"created_at"`
	LastUsedAt  time.Time `json:"last_used_at"`
	Expanded    Expanded  `json:"expanded"`
}

// Expanded contém informações detalhadas da instância.
type Expanded struct {
	Architecture string `json:"architecture"`
	CPU          int    `json:"cpu"`
	Memory       int    `json:"memory"` // MB
	Disk         int    `json:"disk"`   // MB
	Network      []NetworkInterface `json:"network"`
}

// NetworkInterface representa uma interface de rede.
type NetworkInterface struct {
	Name      string `json:"name"`
	Type      string `json:"type"`   // physical, bridge, etc.
	MAC       string `json:"mac"`
	MTU       int    `json:"mtu"`
	Addresses []Address `json:"addresses"`
}

// Address representa um endereço de rede.
type Address struct {
	Family  string `json:"family"` // inet ou inet6
	Address string `json:"address"`
	Scope   string `json:"scope"`  // local ou global
}

// Snapshot representa um snapshot de uma instância.
type Snapshot struct {
	Name        string    `json:"name"`
	Instance    string    `json:"instance"`
	Project     string    `json:"project"`
	Stateful    bool      `json:"stateful"`
	CreatedAt   time.Time `json:"created_at"`
	Expired     bool      `json:"expired"`
}

// Client é o cliente para comunicação com o Incus.
type Client struct {
	baseURL    string
	httpClient *http.Client
	certFile   string
	keyFile    string
	caFile     string
}

// NewClient cria um novo cliente Incus.
func NewClient(socketPath string) *Client {
	return &Client{
		baseURL: "unix://" + socketPath,
		httpClient: &http.Client{
			Timeout: 30 * time.Second,
		},
	}
}

// NewHTTPClient cria um cliente Incus via HTTP.
func NewHTTPClient(baseURL string) *Client {
	return &Client{
		baseURL: baseURL,
		httpClient: &http.Client{
			Timeout: 30 * time.Second,
		},
	}
}

// ListInstances lista todas as instâncias no Incus.
func (c *Client) ListInstances(ctx context.Context) ([]Instance, error) {
	req, err := http.NewRequestWithContext(ctx, "GET", c.baseURL+"/1.0/instances?recursion=1", nil)
	if err != nil {
		return nil, fmt.Errorf("failed to create request: %w", err)
	}

	resp, err := c.httpClient.Do(req)
	if err != nil {
		return nil, fmt.Errorf("failed to list instances: %w", err)
	}
	defer resp.Body.Close()

	if resp.StatusCode != http.StatusOK {
		return nil, fmt.Errorf("unexpected status: %d", resp.StatusCode)
	}

	var result struct {
		Type string   `json:"type"`
		Data []string `json:"data"`
	}
	if err := json.NewDecoder(resp.Body).Decode(&result); err != nil {
		return nil, fmt.Errorf("failed to decode response: %w", err)
	}

	var instances []Instance
	for _, url := range result.Data {
		inst, err := c.GetInstance(ctx, url)
		if err != nil {
			// Pular instâncias que não podem ser lidas
			continue
		}
		instances = append(instances, *inst)
	}

	return instances, nil
}

// GetInstance obtém detalhes de uma instância específica.
func (c *Client) GetInstance(ctx context.Context, instanceURL string) (*Instance, error) {
	req, err := http.NewRequestWithContext(ctx, "GET", instanceURL, nil)
	if err != nil {
		return nil, fmt.Errorf("failed to create request: %w", err)
	}

	resp, err := c.httpClient.Do(req)
	if err != nil {
		return nil, fmt.Errorf("failed to get instance: %w", err)
	}
	defer resp.Body.Close()

	if resp.StatusCode != http.StatusOK {
		return nil, fmt.Errorf("unexpected status: %d", resp.StatusCode)
	}

	var result struct {
		Type string `json:"type"`
		Data struct {
			Name      string    `json:"name"`
			Type      string    `json:"type"`   // container ou virtual-machine
			Status    string    `json:"status"`
			Project   string    `json:"project"`
			CreatedAt time.Time `json:"created_at"`
			LastUsedAt time.Time `json:"last_used_at"`
			Expanded   Expanded  `json:"expanded"`
		} `json:"data"`
	}
	if err := json.NewDecoder(resp.Body).Decode(&result); err != nil {
		return nil, fmt.Errorf("failed to decode response: %w", err)
	}

	return &Instance{
		ID:         result.Data.Name,
		Name:       result.Data.Name,
		Type:       result.Data.Type,
		Status:     result.Data.Status,
		Project:    result.Data.Project,
		CreatedAt:  result.Data.CreatedAt,
		LastUsedAt: result.Data.LastUsedAt,
		Expanded:   result.Data.Expanded,
	}, nil
}

// ListSnapshots lista os snapshots de uma instância.
func (c *Client) ListSnapshots(ctx context.Context, instanceName, project string) ([]Snapshot, error) {
	url := fmt.Sprintf("%s/1.0/instances/%s/snapshots?recursion=1", c.baseURL, instanceName)
	if project != "" && project != "default" {
		url += "?project=" + project
	}

	req, err := http.NewRequestWithContext(ctx, "GET", url, nil)
	if err != nil {
		return nil, fmt.Errorf("failed to create request: %w", err)
	}

	resp, err := c.httpClient.Do(req)
	if err != nil {
		return nil, fmt.Errorf("failed to list snapshots: %w", err)
	}
	defer resp.Body.Close()

	if resp.StatusCode != http.StatusOK {
		return nil, fmt.Errorf("unexpected status: %d", resp.StatusCode)
	}

	var result struct {
		Type string   `json:"type"`
		Data []string `json:"data"`
	}
	if err := json.NewDecoder(resp.Body).Decode(&result); err != nil {
		return nil, fmt.Errorf("failed to decode response: %w", err)
	}

	var snapshots []Snapshot
	for _, url := range result.Data {
		snap, err := c.GetSnapshot(ctx, url)
		if err != nil {
			continue
		}
		snapshots = append(snapshots, *snap)
	}

	return snapshots, nil
}

// GetSnapshot obtém detalhes de um snapshot.
func (c *Client) GetSnapshot(ctx context.Context, snapshotURL string) (*Snapshot, error) {
	req, err := http.NewRequestWithContext(ctx, "GET", snapshotURL, nil)
	if err != nil {
		return nil, fmt.Errorf("failed to create request: %w", err)
	}

	resp, err := c.httpClient.Do(req)
	if err != nil {
		return nil, fmt.Errorf("failed to get snapshot: %w", err)
	}
	defer resp.Body.Close()

	if resp.StatusCode != http.StatusOK {
		return nil, fmt.Errorf("unexpected status: %d", resp.StatusCode)
	}

	var result struct {
		Type string `json:"type"`
		Data struct {
			Name      string    `json:"name"`
			Stateful  bool      `json:"stateful"`
			CreatedAt time.Time `json:"created_at"`
			Expired   bool      `json:"expired"`
		} `json:"data"`
	}
	if err := json.NewDecoder(resp.Body).Decode(&result); err != nil {
		return nil, fmt.Errorf("failed to decode response: %w", err)
	}

	return &Snapshot{
		Name:      result.Data.Name,
		Stateful:  result.Data.Stateful,
		CreatedAt: result.Data.CreatedAt,
		Expired:   result.Data.Expired,
	}, nil
}

// CreateSnapshot cria um snapshot de uma instância.
func (c *Client) CreateSnapshot(ctx context.Context, instanceName, snapshotName, project string) (*Snapshot, error) {
	payload := map[string]interface{}{
		"name":   snapshotName,
		"stateful": false,
	}

	data, err := json.Marshal(payload)
	if err != nil {
		return nil, fmt.Errorf("failed to marshal payload: %w", err)
	}

	url := fmt.Sprintf("%s/1.0/instances/%s/snapshots", c.baseURL, instanceName)
	if project != "" && project != "default" {
		url += "?project=" + project
	}

	req, err := http.NewRequestWithContext(ctx, "POST", url, bytes.NewReader(data))
	if err != nil {
		return nil, fmt.Errorf("failed to create request: %w", err)
	}
	req.Header.Set("Content-Type", "application/json")

	resp, err := c.httpClient.Do(req)
	if err != nil {
		return nil, fmt.Errorf("failed to create snapshot: %w", err)
	}
	defer resp.Body.Close()

	if resp.StatusCode != http.StatusOK && resp.StatusCode != http.StatusCreated {
		return nil, fmt.Errorf("unexpected status: %d", resp.StatusCode)
	}

	var result struct {
		Type string `json:"type"`
		Data struct {
			Name      string    `json:"name"`
			Stateful  bool      `json:"stateful"`
			CreatedAt time.Time `json:"created_at"`
		} `json:"data"`
	}
	if err := json.NewDecoder(resp.Body).Decode(&result); err != nil {
		return nil, fmt.Errorf("failed to decode response: %w", err)
	}

	return &Snapshot{
		Name:      result.Data.Name,
		Stateful:  result.Data.Stateful,
		CreatedAt: result.Data.CreatedAt,
	}, nil
}

// DeleteSnapshot remove um snapshot.
func (c *Client) DeleteSnapshot(ctx context.Context, instanceName, snapshotName, project string) error {
	url := fmt.Sprintf("%s/1.0/instances/%s/snapshots/%s", c.baseURL, instanceName, snapshotName)
	if project != "" && project != "default" {
		url += "?project=" + project
	}

	req, err := http.NewRequestWithContext(ctx, "DELETE", url, nil)
	if err != nil {
		return fmt.Errorf("failed to create request: %w", err)
	}

	resp, err := c.httpClient.Do(req)
	if err != nil {
		return fmt.Errorf("failed to delete snapshot: %w", err)
	}
	defer resp.Body.Close()

	if resp.StatusCode != http.StatusOK && resp.StatusCode != http.StatusNoContent {
		return fmt.Errorf("unexpected status: %d", resp.StatusCode)
	}

	return nil
}

var _ = io.EOF // usar io para evitar import não usado