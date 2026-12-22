package buckets

import (
	"net"
	"net/url"
	"slices"
	"strconv"
	"strings"
)

type Endpoint struct {
	address string
}

func (Endpoint) schemes() []string {
	return []string{"https://", "http://"}
}

func (Endpoint) amazonSuffix() string {
	return ".amazonaws.com"
}

func (Endpoint) Ports() []int {
	return []int{80, 443, 8080, 9000, 15811}
}

func (Endpoint) PortsText(ports []int) string {
	words := []string{}
	for _, port := range ports {
		words = append(words, strconv.Itoa(port))
	}
	last := len(words) - 1
	return strings.Join(words[:last], ", ") + " or " + words[last]
}

func (Endpoint) usualPorts() map[string]int {
	return map[string]int{"http": 80, "https": 443}
}

func (endpoint Endpoint) Plain() string {
	return strings.ToLower(strings.TrimRight(strings.TrimSpace(endpoint.address), "/"))
}

func (endpoint Endpoint) IsWeb() bool {
	return endpoint.hasWebScheme() && endpoint.Host().Host != ""
}

func (endpoint Endpoint) hasWebScheme() bool {
	return slices.ContainsFunc(endpoint.schemes(), func(scheme string) bool {
		return strings.HasPrefix(strings.TrimSpace(endpoint.address), scheme)
	})
}

func (endpoint Endpoint) parsed() *url.URL {
	parsed, err := url.Parse(endpoint.Plain())
	if err != nil {
		return &url.URL{}
	}
	return parsed
}

func (endpoint Endpoint) Host() HostEntry {
	parsed := endpoint.parsed()
	host := parsed.Hostname()
	return HostEntry{Host: host, Port: endpoint.portOf(parsed), Local: endpoint.isLoopback(host)}
}

func (endpoint Endpoint) portOf(parsed *url.URL) int {
	port, err := strconv.Atoi(parsed.Port())
	if err != nil {
		return endpoint.usualPorts()[parsed.Scheme]
	}
	return port
}

func (Endpoint) isLoopback(host string) bool {
	address := net.ParseIP(host)
	return address != nil && address.IsLoopback()
}

func (endpoint Endpoint) IsLocalhostName() bool {
	host := endpoint.Host().Host
	return host == "localhost" || strings.HasSuffix(host, ".localhost")
}

func (endpoint Endpoint) IsAmazon() bool {
	return strings.HasSuffix(endpoint.Host().Host, endpoint.amazonSuffix())
}

func (endpoint Endpoint) HasAllowedPort(ports []int) bool {
	return slices.Contains(ports, endpoint.Host().Port)
}

func NewEndpoint(address string) Endpoint {
	return Endpoint{address: address}
}
