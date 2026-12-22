// proton-mail: Proton Mail custom domains and addresses as declared state.
//
// Proton has no public API for these, so this speaks the API its own clients
// use, through Proton's go-proton-api (the library Proton Bridge is built
// on), identifying itself honestly as kagamizo-proton-mail.
//
//	proton-mail login            sign in (password from the environment, the
//	                             2FA code from stdin), unlock the keys
//	proton-mail plan  <state>    declared domains and addresses against Proton
//	proton-mail apply <state>    add missing domains, create missing addresses
//	                             (with their keys), set catch-alls; --prune
//	                             disables addresses no longer declared
//	proton-mail domains          the live domains with their DNS states, JSON
//
// Every command but login runs from a saved session, PROTON_MAIL_SESSION
// (JSON: UID, RefreshToken, KeyPass). Proton rotates the refresh token on use,
// so each run writes the new session to file descriptor 3 for the caller to
// store; nothing secret is ever printed.
package main

import (
	"bufio"
	"bytes"
	"context"
	"crypto/rand"
	"encoding/hex"
	"encoding/base64"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"os"
	"regexp"
	"sort"
	"strconv"
	"path/filepath"
	"strings"
	"time"

	"github.com/ProtonMail/go-proton-api"
	"github.com/ProtonMail/gopenpgp/v2/crypto"
	"github.com/go-resty/resty/v2"
)

const (
	hostURL = proton.DefaultHostURL
	// Proton validates the app-version's platform prefix; `other` is refused
	// ("Platform `other` is not valid"), so we present as the web mail client.
	// Overridable for probing which client version the API accepts.
)

var appVersion = func() string {
	if v := os.Getenv("PROTON_APP_VERSION"); v != "" {
		return v
	}
	return "web-mail@6.0.0"
}()

type session struct {
	UID          string
	RefreshToken string
	KeyPass      []byte
}

// The declared state, rendered from the identity model by the Nix wrapper.
type state struct {
	Domains map[string]struct {
		// Mailboxes: local part -> display name.
		Addresses map[string]string
		// Local part of the address that receives mail to undeclared ones.
		CatchAll string
		// What the repo declares for the domain's DNS, to tell whether it
		// still matches what Proton asks for.
		Declared *struct {
			Verification string
			DkimID       string
		}
	}
}

type domain struct {
	ID          string
	DomainName  string
	VerifyCode  string
	State       int
	VerifyState int
	MxState     int
	SpfState    int
	DmarcState  int
	DKIM        struct {
		State  int
		Config []struct{ Hostname, CNAME string }
	}
	CatchAll string `json:",omitempty"`
}

func main() {
	if err := run(); err != nil {
		fmt.Fprintln(os.Stderr, "proton-mail:", err)
		os.Exit(1)
	}
}

func run() error {
	usage := errors.New("usage: proton-mail <login | plan <state> | apply <state> [--prune] | domains | addresses | inventory | label-create NAME [--folder] | archive LABEL [LIMIT] | filters | filter-create NAME SIEVE | sender-scan [LIMIT] | find-messages QUERY [LIMIT] | inbox-purge --domains FILE [--keep FILE] [--apply]>")
	if len(os.Args) < 2 {
		return usage
	}
	ctx := context.Background()
	m := proton.New(proton.WithHostURL(hostURL), proton.WithAppVersion(appVersion))
	defer m.Close()

	if os.Args[1] == "login" {
		return login(ctx, m)
	}

	a, err := resume(ctx, m)
	if err != nil {
		return err
	}
	defer a.c.Close()

	switch os.Args[1] {
	case "domains":
		ds, err := a.domains(ctx)
		if err != nil {
			return err
		}
		return json.NewEncoder(os.Stdout).Encode(ds)
	case "addresses":
		ads, err := a.addresses(ctx)
		if err != nil {
			return err
		}
		return json.NewEncoder(os.Stdout).Encode(ads)
	case "inventory":
		inv, err := a.inventory(ctx, 25)
		if err != nil {
			return err
		}
		return json.NewEncoder(os.Stdout).Encode(inv)
	case "label-create":
		if len(os.Args) < 3 {
			return usage
		}
		l, err := a.createLabel(ctx, os.Args[2], len(os.Args) > 3 && os.Args[3] == "--folder")
		if err != nil {
			return err
		}
		return json.NewEncoder(os.Stdout).Encode(l)
	case "archive":
		if len(os.Args) < 3 {
			return usage
		}
		limit := 500
		if len(os.Args) > 3 {
			if n, err := strconv.Atoi(os.Args[3]); err == nil {
				limit = n
			}
		}
		n, err := a.archive(ctx, os.Args[2], limit)
		fmt.Fprintf(os.Stderr, "proton-mail: archived %d messages under %q (Inbox label removed)\n", n, os.Args[2])
		return err
	case "sender-scan":
		// Walk the Inbox metadata pages and aggregate by sender domain and
		// sender address: the map for "is this an account with a Pass login,
		// or noise to drop". Read-only.
		limit := 100000
		if len(os.Args) > 2 {
			if n, err := strconv.Atoi(os.Args[2]); err == nil {
				limit = n
			}
		}
		scan, err := a.senderScan(ctx, limit)
		if err != nil {
			return err
		}
		return json.NewEncoder(os.Stdout).Encode(scan)
	case "attachment-get":
		// attachment-get MESSAGE_ID OUTDIR — download and decrypt every
		// attachment of a message into OUTDIR (mode 0600), printing the file
		// names and sizes. The keyring is the unlocked user keyring.
		if len(os.Args) < 4 {
			return usage
		}
		if err := a.attachmentGet(ctx, os.Args[2], os.Args[3]); err != nil {
			return err
		}
		return nil
	case "find-messages":
		// find-messages QUERY [LIMIT] — scan message metadata (all mail) for
		// subject or sender containing QUERY (case-insensitive), print id,
		// date, sender, subject, attachments. Read-only.
		if len(os.Args) < 3 {
			return usage
		}
		q := os.Args[2]
		limit := 200000
		if len(os.Args) > 3 {
			if n, err := strconv.Atoi(os.Args[3]); err == nil {
				limit = n
			}
		}
		return a.findMessages(ctx, q, limit)
	case "inbox-purge":
		// inbox-purge --domains FILE [--keep FILE] [--apply] [--limit N]
		// Delete Inbox messages whose sender domain is in FILE (one per line,
		// exact or suffix match), except domains in --keep. Prints what it
		// would delete; --apply deletes. Reads the whole inbox when needed.
		if err := a.purge(ctx, os.Args[2:]); err != nil {
			return err
		}
		return nil
	case "filters":
		fs, err := a.filters(ctx)
		if err != nil {
			return err
		}
		return json.NewEncoder(os.Stdout).Encode(fs)
	case "filter-create":
		if len(os.Args) < 4 {
			return usage
		}
		f, err := a.createFilter(ctx, os.Args[2], os.Args[3])
		if err != nil {
			return err
		}
		return json.NewEncoder(os.Stdout).Encode(f)
	case "plan", "apply":
		if len(os.Args) < 3 {
			return usage
		}
		raw, err := os.ReadFile(os.Args[2])
		if err != nil {
			return err
		}
		var want state
		if err := json.Unmarshal(raw, &want); err != nil {
			return fmt.Errorf("state: %w", err)
		}
		prune := len(os.Args) > 3 && os.Args[3] == "--prune"
		return a.reconcile(ctx, want, os.Args[1] == "apply", prune)
	}
	return usage
}

// --- sessions -------------------------------------------------------------

func login(ctx context.Context, m *proton.Manager) error {
	user, pass := os.Getenv("PROTON_USERNAME"), os.Getenv("PROTON_PASSWORD")
	if user == "" || pass == "" {
		return errors.New("login needs PROTON_USERNAME and PROTON_PASSWORD (from secretspec)")
	}

	// The current API requires Intent on /auth/v4/info; go-proton-api's
	// AuthInfoReq carries only Username, so add it for that one route.
	m.AddPreRequestHook(func(_ *resty.Client, r *resty.Request) error {
		if strings.HasSuffix(r.URL, "/auth/v4/info") {
			if req, ok := r.Body.(proton.AuthInfoReq); ok {
				r.Body = struct {
					Username string
					Intent   string
				}{req.Username, "Proton"}
			}
		}
		return nil
	})

	c, auth, err := m.NewClientWithLogin(ctx, user, []byte(pass))
	var apiErr *proton.APIError
	if errors.As(err, &apiErr) && apiErr.IsHVError() {
		// Human verification: a link for the owner to open, like any 2FA.
		hv, herr := apiErr.GetHVDetails()
		if herr != nil {
			return herr
		}
		fmt.Fprintf(os.Stderr, "Proton asks for human verification. Open, complete, then press Enter:\n  https://verify.proton.me/?methods=%s&token=%s\n",
			strings.Join(hv.Methods, ","), hv.Token)
		if _, err := bufio.NewReader(os.Stdin).ReadString('\n'); err != nil {
			return err
		}
		c, auth, err = m.NewClientWithLoginWithHVToken(ctx, user, []byte(pass), hv)
	}
	if err != nil {
		return fmt.Errorf("login: %w", err)
	}
	defer c.Close()

	if auth.TwoFA.Enabled&proton.HasTOTP != 0 {
		fmt.Fprintln(os.Stderr, "2FA code:")
		code, err := bufio.NewReader(os.Stdin).ReadString('\n')
		if err != nil {
			return err
		}
		if err := c.Auth2FA(ctx, proton.Auth2FAReq{TwoFactorCode: strings.TrimSpace(code)}); err != nil {
			return fmt.Errorf("2FA: %w", err)
		}
	} else if auth.TwoFA.Enabled != 0 {
		return errors.New("only a TOTP code is supported as the second factor")
	}

	u, err := c.GetUser(ctx)
	if err != nil {
		return err
	}
	salts, err := c.GetSalts(ctx)
	if err != nil {
		return err
	}
	keyPass, err := salts.SaltForKey([]byte(pass), u.Keys.Primary().ID)
	if err != nil {
		return err
	}
	if _, err := u.Keys.Unlock(keyPass, nil); err != nil {
		return fmt.Errorf("unlocking the account keys: %w", err)
	}
	fmt.Fprintf(os.Stderr, "signed in as %s\n", u.Email)
	return save(session{UID: auth.UID, RefreshToken: auth.RefreshToken, KeyPass: keyPass})
}

// save writes the session to fd 3, which the wrapper pipes into secretspec.
func save(s session) error {
	f := os.NewFile(3, "session")
	if f == nil {
		return errors.New("no file descriptor 3 to save the session to")
	}
	defer f.Close()
	return json.NewEncoder(f).Encode(s)
}

type api struct {
	c      *proton.Client
	uid    string
	access string
	userKR *crypto.KeyRing
	keyPass []byte
	user   proton.User
}

func resume(ctx context.Context, m *proton.Manager) (*api, error) {
	var s session
	if err := json.Unmarshal([]byte(os.Getenv("PROTON_MAIL_SESSION")), &s); err != nil || s.UID == "" {
		return nil, errors.New("no session: run `proton-mail login` first")
	}
	c, auth, err := m.NewClientWithRefresh(ctx, s.UID, s.RefreshToken)
	if err != nil {
		return nil, fmt.Errorf("resuming the session (log in again): %w", err)
	}
	if err := save(session{UID: auth.UID, RefreshToken: auth.RefreshToken, KeyPass: s.KeyPass}); err != nil {
		return nil, err
	}
	u, err := c.GetUser(ctx)
	if err != nil {
		return nil, err
	}
	kr, err := u.Keys.Unlock(s.KeyPass, nil)
	if err != nil {
		return nil, fmt.Errorf("unlocking the account keys: %w", err)
	}
	return &api{c: c, uid: auth.UID, access: auth.AccessToken, userKR: kr, user: u, keyPass: s.KeyPass}, nil
}

// do calls a route go-proton-api does not wrap, with the session's tokens.
func (a *api) do(ctx context.Context, method, path string, body, out any) error {
	var r io.Reader
	if body != nil {
		b, err := json.Marshal(body)
		if err != nil {
			return err
		}
		r = bytes.NewReader(b)
	}
	req, err := http.NewRequestWithContext(ctx, method, hostURL+path, r)
	if err != nil {
		return err
	}
	req.Header.Set("Authorization", "Bearer "+a.access)
	req.Header.Set("x-pm-uid", a.uid)
	req.Header.Set("x-pm-appversion", appVersion)
	req.Header.Set("Content-Type", "application/json")
	res, err := http.DefaultClient.Do(req)
	if err != nil {
		return err
	}
	defer res.Body.Close()
	raw, err := io.ReadAll(res.Body)
	if err != nil {
		return err
	}
	var e struct {
		Code  int
		Error string
	}
	_ = json.Unmarshal(raw, &e)
	if res.StatusCode >= 300 || (e.Code != 0 && e.Code != 1000 && e.Code != 1001) {
		return fmt.Errorf("%s %s: %d %s", method, path, e.Code, e.Error)
	}
	if out != nil {
		return json.Unmarshal(raw, out)
	}
	return nil
}

// --- domains and addresses ------------------------------------------------

func (a *api) domains(ctx context.Context) ([]domain, error) {
	var res struct{ Domains []domain }
	err := a.do(ctx, http.MethodGet, "/core/v4/domains?PageSize=100", nil, &res)
	return res.Domains, err
}

// address is one live Proton address (registered email), as non-secret
// metadata: its domain, status and type.
type address struct {
	Domain      string `json:"domain"`
	Email       string `json:"email"`
	Status      string `json:"status"`
	Type        string `json:"type"`
	DisplayName string `json:"displayName,omitempty"`
	Send        bool   `json:"send"`
	Receive     bool   `json:"receive"`
}

func addressStatus(s proton.AddressStatus) string {
	switch s {
	case proton.AddressStatusEnabled:
		return "enabled"
	case proton.AddressStatusDisabled:
		return "disabled"
	case proton.AddressStatusDeleting:
		return "deleting"
	default:
		return "unknown"
	}
}

func addressType(t proton.AddressType) string {
	switch t {
	case proton.AddressTypeOriginal:
		return "original"
	case proton.AddressTypeAlias:
		return "alias"
	case proton.AddressTypeCustom:
		return "custom"
	case proton.AddressTypePremium:
		return "premium"
	case proton.AddressTypeExternal:
		return "external"
	default:
		return "unknown"
	}
}

func (a *api) addresses(ctx context.Context) ([]address, error) {
	ads, err := a.c.GetAddresses(ctx)
	if err != nil {
		return nil, err
	}
	out := make([]address, 0, len(ads))
	for _, ad := range ads {
		domain := ""
		if i := strings.LastIndex(ad.Email, "@"); i >= 0 {
			domain = ad.Email[i+1:]
		}
		out = append(out, address{
			Domain:      domain,
			Email:       ad.Email,
			Status:      addressStatus(ad.Status),
			Type:        addressType(ad.Type),
			DisplayName: ad.DisplayName,
			Send:        bool(ad.Send),
			Receive:     bool(ad.Receive),
		})
	}
	sort.Slice(out, func(i, j int) bool {
		if out[i].Domain != out[j].Domain {
			return out[i].Domain < out[j].Domain
		}
		return out[i].Email < out[j].Email
	})
	return out, nil
}

// --- inventory (read-only) ------------------------------------------------

// labelInfo is one Proton label or folder with its live counts.
type labelInfo struct {
	ID       string   `json:"id"`
	Name     string   `json:"name"`
	Type     string   `json:"type"`
	ParentID string   `json:"parentId,omitempty"`
	Path     []string `json:"path,omitempty"`
	Total    int      `json:"total"`
	Unread   int      `json:"unread"`
}

func labelTypeName(t int) string {
	switch t {
	case 1:
		return "label"
	case 2:
		return "contact-group"
	case 3:
		return "folder"
	case 4:
		return "system"
	default:
		return "unknown"
	}
}

func (a *api) labels(ctx context.Context) ([]labelInfo, error) {
	type rawLabel struct {
		ID       string
		Name     string
		Type     int
		Path     string
		ParentID string
		Total    int
		Unread   int
	}
	out := make([]labelInfo, 0)
	// 1 = labels, 3 = folders, 4 = system labels; each is its own call.
	for _, t := range []int{1, 3, 4} {
		var res struct{ Labels []rawLabel }
		if err := a.do(ctx, http.MethodGet, fmt.Sprintf("/core/v4/labels?Type=%d", t), nil, &res); err != nil {
			return nil, err
		}
		for _, l := range res.Labels {
			var path []string
			if l.Path != "" {
				path = strings.Split(l.Path, "/")
			}
			out = append(out, labelInfo{
				ID:       l.ID,
				Name:     l.Name,
				Type:     labelTypeName(l.Type),
				ParentID: l.ParentID,
				Path:     path,
				Total:    l.Total,
				Unread:   l.Unread,
			})
		}
	}
	sort.Slice(out, func(i, j int) bool {
		if out[i].Type != out[j].Type {
			return out[i].Type < out[j].Type
		}
		return out[i].Name < out[j].Name
	})
	// The labels endpoint carries no counts; ask the message index per label.
	for i := range out {
		if n, err := a.count(ctx, out[i].ID, false); err == nil {
			out[i].Total = n
		}
		if n, err := a.count(ctx, out[i].ID, true); err == nil {
			out[i].Unread = n
		}
	}
	return out, nil
}

// count is the number of messages under a label (unread only when unread).
func (a *api) count(ctx context.Context, labelID string, unread bool) (int, error) {
	var res struct{ Total int }
	path := fmt.Sprintf("/mail/v4/messages?PageSize=1&LabelID=%s", labelID)
	if unread {
		path += "&Unread=1"
	}
	if err := a.do(ctx, http.MethodGet, path, nil, &res); err != nil {
		return 0, err
	}
	return res.Total, nil
}

// createLabel makes one label (or folder) and returns it. Idempotence is the
// caller's: a duplicate name is Cloudflare's business, not ours.
func (a *api) createLabel(ctx context.Context, name string, folder bool) (labelInfo, error) {
	t := proton.LabelTypeLabel
	if folder {
		t = proton.LabelTypeFolder
	}
	l, err := a.c.CreateLabel(ctx, proton.CreateLabelReq{Name: name, Color: "#8080FF", Type: t})
	if err != nil {
		return labelInfo{}, err
	}
	return labelInfo{ID: l.ID, Name: l.Name, Type: labelTypeName(int(l.Type))}, nil
}

// archive removes the Inbox label from up to limit messages carrying the named
// label, so imported mail leaves the inbox while keeping its own label. The
// API caps a page at 150 messages, so pages are read in order (the client
// multiplexes one connection, so concurrent reads do not help) and the unlabel
// calls are batched, which is the real saving: one call per batch, not per page.
func (a *api) archive(ctx context.Context, labelName string, limit int) (int, error) {
	labels, err := a.labels(ctx)
	if err != nil {
		return 0, err
	}
	id := ""
	for _, l := range labels {
		if strings.EqualFold(l.Name, labelName) {
			id = l.ID
			break
		}
	}
	if id == "" {
		return 0, fmt.Errorf("no label or folder named %q", labelName)
	}

	const pageSize = 150
	const batch = 500
	pages := (limit + pageSize - 1) / pageSize
	all := make([]string, 0, limit)
	for p := 0; p < pages && len(all) < limit; p++ {
		var res struct {
			Messages []struct{ ID string }
		}
		path := fmt.Sprintf("/mail/v4/messages?PageSize=%d&Page=%d&LabelID=%s", pageSize, p, id)
		if err := a.do(ctx, http.MethodGet, path, nil, &res); err != nil {
			return 0, err
		}
		if len(res.Messages) == 0 {
			break
		}
		for _, m := range res.Messages {
			all = append(all, m.ID)
		}
	}
	if len(all) > limit {
		all = all[:limit]
	}
	if len(all) == 0 {
		return 0, nil
	}

	total := 0
	for i := 0; i < len(all); i += batch {
		end := i + batch
		if end > len(all) {
			end = len(all)
		}
		if err := a.c.UnlabelMessages(ctx, all[i:end], proton.InboxLabel); err != nil {
			return total, fmt.Errorf("after %d: %w", total, err)
		}
		total += end - i
	}
	return total, nil
}

// filterInfo is one Proton filter (a Sieve script).
type filterInfo struct {
	ID     string `json:"id"`
	Name   string `json:"name"`
	Status int    `json:"status"`
}

func (a *api) filters(ctx context.Context) ([]filterInfo, error) {
	var res struct{ Filters []filterInfo }
	if err := a.do(ctx, http.MethodGet, "/mail/v4/filters", nil, &res); err != nil {
		return nil, err
	}
	return res.Filters, nil
}

// createFilter makes one enabled, lowest-priority filter from a Sieve script.
func (a *api) createFilter(ctx context.Context, name, sieve string) (filterInfo, error) {
	var res struct{ Filter filterInfo }
	body := map[string]any{
		"Name":        name,
		"Description": "declared by modules/proton-mail",
		"Sieve":       sieve,
		"Status":      1,
		"Priority":    1,
	}
	if err := a.do(ctx, http.MethodPost, "/mail/v4/filters", body, &res); err != nil {
		return filterInfo{}, err
	}
	return res.Filter, nil
}

// scanSender is one sender address's footprint in the inbox.
type scanSender struct {
	Address string `json:"address"`
	Name    string `json:"name,omitempty"`
	Count   int    `json:"count"`
	Unread  int    `json:"unread"`
	Replied int    `json:"replied"`
	First   int64  `json:"first"`
	Last    int64  `json:"last"`
}

// scanDomain is one sender domain's footprint, rolled up from its senders.
type scanDomain struct {
	Domain  string       `json:"domain"`
	Count   int          `json:"count"`
	Unread  int          `json:"unread"`
	Replied int          `json:"replied"`
	Senders []scanSender `json:"senders"`
}

type senderScan struct {
	Total   int          `json:"total"`
	Scanned int          `json:"scanned"`
	Domains []scanDomain `json:"domains"`
}

func domainOf(addr string) string {
	if i := strings.LastIndex(addr, "@"); i >= 0 {
		return strings.ToLower(addr[i+1:])
	}
	return ""
}

// senderScan pages through the inbox's message metadata (subject never read)
// and aggregates senders by domain: volume, unread, whether the thread was
// answered, and the date range. Nothing is stored.
func (a *api) senderScan(ctx context.Context, limit int) (senderScan, error) {
	byAddr := map[string]*scanSender{}
	name := map[string]string{}
	total := 0
	scanned := 0
	for page := 0; scanned < limit; page++ {
		var res struct {
			Total    int
			Messages []struct {
				Sender struct {
					Address string
					Name    string
				}
				Unread    int `json:"Unread"`
				IsReplied int `json:"IsReplied"`
				Time      int64
			}
		}
		path := fmt.Sprintf("/mail/v4/messages?PageSize=150&Page=%d&LabelID=%s", page, proton.InboxLabel)
		if err := a.do(ctx, http.MethodGet, path, nil, &res); err != nil {
			return senderScan{}, err
		}
		total = res.Total
		if len(res.Messages) == 0 {
			break
		}
		for _, m := range res.Messages {
			addr := strings.ToLower(strings.TrimSpace(m.Sender.Address))
			if addr == "" {
				continue
			}
			s := byAddr[addr]
			if s == nil {
				s = &scanSender{Address: addr}
				byAddr[addr] = s
			}
			if name[addr] == "" {
				name[addr] = m.Sender.Name
			}
			s.Count++
			if m.Unread != 0 {
				s.Unread++
			}
			if m.IsReplied != 0 {
				s.Replied++
			}
			if s.First == 0 || m.Time < s.First {
				s.First = m.Time
			}
			if m.Time > s.Last {
				s.Last = m.Time
			}
		}
		scanned += len(res.Messages)
	}
	byDomain := map[string]*scanDomain{}
	for addr, s := range byAddr {
		s.Name = name[addr]
		d := domainOf(addr)
		dom := byDomain[d]
		if dom == nil {
			dom = &scanDomain{Domain: d}
			byDomain[d] = dom
		}
		dom.Count += s.Count
		dom.Unread += s.Unread
		dom.Replied += s.Replied
		dom.Senders = append(dom.Senders, *s)
	}
	out := make([]scanDomain, 0, len(byDomain))
	for _, d := range byDomain {
		sort.Slice(d.Senders, func(i, j int) bool { return d.Senders[i].Count > d.Senders[j].Count })
		out = append(out, *d)
	}
	sort.Slice(out, func(i, j int) bool { return out[i].Count > out[j].Count })
	return senderScan{Total: total, Scanned: scanned, Domains: out}, nil
}

// addressKRings unlocks the user ring and every address ring together — the
// library's Unlock handles address keys that are unlocked by passphrase or by
// a token encrypted to the user key.
func (a *api) addressKRings(ctx context.Context) ([]*crypto.KeyRing, error) {
	ads, err := a.c.GetAddresses(ctx)
	if err != nil {
		return nil, err
	}
	_, addrKRs, err := proton.Unlock(a.user, ads, a.keyPass, nil)
	if err != nil {
		return nil, err
	}
	out := make([]*crypto.KeyRing, 0, len(addrKRs))
	for _, kr := range addrKRs {
		out = append(out, kr)
	}
	return out, nil
}

// attachmentGet downloads and decrypts each attachment of a message into
// outdir (0600), printing its name and size. The attachments are PGP split
// messages: KeyPackets plus the downloaded ciphertext, decrypted with the
// receiving address's keyring (the user ring as a fallback).
func (a *api) attachmentGet(ctx context.Context, messageID, outdir string) error {
	msg, err := a.c.GetMessage(ctx, messageID)
	if err != nil {
		return err
	}
	if len(msg.Attachments) == 0 {
		return fmt.Errorf("message %s has no attachments", messageID)
	}
	if err := os.MkdirAll(outdir, 0o700); err != nil {
		return err
	}
	rings, err := a.addressKRings(ctx)
	if err != nil {
		return err
	}
	rings = append([]*crypto.KeyRing{a.userKR}, rings...)
	for _, att := range msg.Attachments {
		data, err := a.c.GetAttachment(ctx, att.ID)
		if err != nil {
			return fmt.Errorf("%s: %w", att.Name, err)
		}
		kps, err := base64.StdEncoding.DecodeString(att.KeyPackets)
		if err != nil {
			return fmt.Errorf("%s: key packets: %w", att.Name, err)
		}
		pgpMsg := crypto.NewPGPSplitMessage(kps, data).GetPGPMessage()
		var dec *crypto.PlainMessage
		var lastErr error
		for _, kr := range rings {
			d, derr := kr.Decrypt(pgpMsg, nil, crypto.GetUnixTime())
			if derr == nil {
				dec = d
				break
			}
			lastErr = derr
		}
		if dec == nil {
			return fmt.Errorf("%s: decrypt: %w", att.Name, lastErr)
		}
		name := filepath.Base(att.Name)
		if name == "." || name == ".." || name == "" {
			name = "attachment"
		}
		path := filepath.Join(outdir, name)
		if err := os.WriteFile(path, dec.GetBinary(), 0o600); err != nil {
			return err
		}
		fmt.Printf("%s\t%d bytes\n", path, len(dec.GetBinary()))
	}
	return nil
}

// findMessages scans message metadata (all mail) for a query in the subject
// or sender, printing matches. It does not read bodies or attachments.
func (a *api) findMessages(ctx context.Context, query string, limit int) error {
	q := strings.ToLower(query)
	enc := json.NewEncoder(os.Stdout)
	scanned := 0
	for page := 0; scanned < limit; page++ {
		var res struct {
			Messages []struct {
				ID       string
				Subject  string
				Sender   struct{ Address, Name string }
				Time     int64
				Unread   int
				NumAttachments int
			}
		}
		path := fmt.Sprintf("/mail/v4/messages?PageSize=150&Page=%d&LabelID=%s", page, proton.AllMailLabel)
		// The list endpoint takes Page, PageSize and LabelID on the query
		// string; fields come back as metadata. The API answers "ID" sort.
		path += "&Sort=ID&Desc=1"
		if err := a.do(ctx, http.MethodGet, path, nil, &res); err != nil {
			// Fall back to the POST style the client uses (X-HTTP-Method-Override).
			var raw json.RawMessage
			err2 := a.do(ctx, http.MethodPost, "/mail/v4/messages?LabelID="+proton.AllMailLabel+"&PageSize=150&Page="+strconv.Itoa(page), nil, &raw)
			if err2 != nil {
				return err
			}
			if uerr := json.Unmarshal(raw, &res); uerr != nil {
				return err
			}
		}
		if len(res.Messages) == 0 {
			break
		}
		for _, m := range res.Messages {
			s := strings.ToLower(m.Subject)
			addr := strings.ToLower(m.Sender.Address)
			name := strings.ToLower(m.Sender.Name)
			if strings.Contains(s, q) || strings.Contains(addr, q) || strings.Contains(name, q) {
				_ = enc.Encode(map[string]any{
					"id":          m.ID,
					"date":        time.Unix(m.Time, 0).UTC().Format("2006-01-02"),
					"sender":      m.Sender.Address,
					"senderName":  m.Sender.Name,
					"subject":     m.Subject,
					"unread":      m.Unread != 0,
					"attachments": m.NumAttachments,
				})
			}
		}
		scanned += len(res.Messages)
	}
	fmt.Fprintf(os.Stderr, "proton-mail: scanned %d messages\n", scanned)
	return nil
}

// purge implements `inbox-purge`: delete Inbox messages whose sender domain is
// in the given file (exact or subdomain match), except the keep list. It reads
// each Inbox metadata page once, collects ids, then deletes in batched,
// parallel calls (the client chunks and parallelizes DeleteMessage itself).
func (a *api) purge(ctx context.Context, args []string) error {
	domainsFile, keepFile, apply, limit := "", "", false, 100000
	for i := 0; i < len(args); i++ {
		switch args[i] {
		case "--domains":
			i++
			if i < len(args) {
				domainsFile = args[i]
			}
		case "--keep":
			i++
			if i < len(args) {
				keepFile = args[i]
			}
		case "--apply":
			apply = true
		case "--limit":
			i++
			if i < len(args) {
				if n, err := strconv.Atoi(args[i]); err == nil {
					limit = n
				}
			}
		}
	}
	if domainsFile == "" {
		return fmt.Errorf("inbox-purge: --domains FILE is required")
	}
	readSet := func(path string) (map[string]bool, error) {
		out := map[string]bool{}
		if path == "" {
			return out, nil
		}
		raw, err := os.ReadFile(path)
		if err != nil {
			return nil, err
		}
		for _, line := range strings.Split(string(raw), "\n") {
			line = strings.ToLower(strings.TrimSpace(line))
			if line != "" && !strings.HasPrefix(line, "#") {
				out[line] = true
			}
		}
		return out, nil
	}
	domains, err := readSet(domainsFile)
	if err != nil {
		return err
	}
	keep, err := readSet(keepFile)
	if err != nil {
		return err
	}
	// A sender matches when its domain is listed, or a listed domain is a
	// parent of it (subdomains count).
	match := func(addr string) bool {
		d := domainOf(addr)
		if keep[d] {
			return false
		}
		if domains[d] {
			return true
		}
		parts := strings.Split(d, ".")
		for i := 1; i+1 < len(parts); i++ {
			if domains[strings.Join(parts[i:], ".")] {
				return true
			}
		}
		return false
	}

	var ids []string
	scanned := 0
	for page := 0; scanned < limit; page++ {
		var res struct {
			Messages []struct {
				ID     string
				Sender struct{ Address string }
			}
		}
		path := fmt.Sprintf("/mail/v4/messages?PageSize=150&Page=%d&LabelID=%s", page, proton.InboxLabel)
		if err := a.do(ctx, http.MethodGet, path, nil, &res); err != nil {
			return err
		}
		if len(res.Messages) == 0 {
			break
		}
		for _, m := range res.Messages {
			if match(m.Sender.Address) {
				ids = append(ids, m.ID)
			}
		}
		scanned += len(res.Messages)
	}
	fmt.Fprintf(os.Stderr, "proton-mail: scanned %d inbox messages, %d match the noisy domains\n", scanned, len(ids))
	if !apply {
		return nil
	}
	// Delete in chunks of 500 so progress is visible and each call is bounded;
	// DeleteMessage itself also chunks and parallelizes inside.
	const batch = 500
	total := 0
	for i := 0; i < len(ids); i += batch {
		end := i + batch
		if end > len(ids) {
			end = len(ids)
		}
		if err := a.c.DeleteMessage(ctx, ids[i:end]...); err != nil {
			return fmt.Errorf("after %d: %w", total, err)
		}
		total += end - i
		fmt.Fprintf(os.Stderr, "proton-mail: trashed %d/%d\n", total, len(ids))
	}
	return nil
}

// sender is one recent correspondent with the number of inbox messages.
type sender struct {
	Address string `json:"address"`
	Name    string `json:"name,omitempty"`
	Count   int    `json:"count"`
}

func (a *api) senders(ctx context.Context, limit int) ([]sender, int, error) {
	var res struct {
		Total    int
		Messages []struct {
			Sender struct {
				Address string
				Name    string
			}
		}
	}
	path := fmt.Sprintf("/mail/v4/messages?PageSize=%d&LabelID=%s", limit, proton.InboxLabel)
	if err := a.do(ctx, http.MethodGet, path, nil, &res); err != nil {
		return nil, 0, err
	}
	counts := map[string]int{}
	names := map[string]string{}
	for _, m := range res.Messages {
		addr := strings.ToLower(strings.TrimSpace(m.Sender.Address))
		if addr == "" {
			continue
		}
		counts[addr]++
		if names[addr] == "" {
			names[addr] = m.Sender.Name
		}
	}
	out := make([]sender, 0, len(counts))
	for addr, n := range counts {
		out = append(out, sender{Address: addr, Name: names[addr], Count: n})
	}
	sort.Slice(out, func(i, j int) bool {
		if out[i].Count != out[j].Count {
			return out[i].Count > out[j].Count
		}
		return out[i].Address < out[j].Address
	})
	return out, res.Total, nil
}

// inventory is the read-only picture of the account's mail: every mailbox,
// every label and folder with its counts, and the busiest recent inbox
// correspondents. It changes nothing.
type inventory struct {
	Mailboxes  []address   `json:"mailboxes"`
	Labels     []labelInfo `json:"labels"`
	InboxTotal int         `json:"inboxTotal"`
	Senders    []sender    `json:"senders"`
}

func (a *api) inventory(ctx context.Context, top int) (inventory, error) {
	mailboxes, err := a.addresses(ctx)
	if err != nil {
		return inventory{}, err
	}
	labels, err := a.labels(ctx)
	if err != nil {
		return inventory{}, err
	}
	senders, total, err := a.senders(ctx, 150)
	if err != nil {
		return inventory{}, err
	}
	if top > 0 && len(senders) > top {
		senders = senders[:top]
	}
	return inventory{Mailboxes: mailboxes, Labels: labels, InboxTotal: total, Senders: senders}, nil
}

func (a *api) refresh(ctx context.Context, id string) (domain, error) {
	var res struct{ Domain domain }
	err := a.do(ctx, http.MethodGet, "/core/v4/domains/"+id+"?Refresh=1", nil, &res)
	return res.Domain, err
}

var dkimID = regexp.MustCompile(`^protonmail\d*\.domainkey\.([^.]+)\.domains\.proton\.ch\.?$`)

// What Proton asks the domain's DNS to carry, in the repo's terms.
func wantDNS(d domain) (verification, dkim string) {
	verification = strings.TrimPrefix(d.VerifyCode, "protonmail-verification=")
	for _, c := range d.DKIM.Config {
		if m := dkimID.FindStringSubmatch(c.CNAME); m != nil {
			return verification, m[1]
		}
	}
	return verification, ""
}

func good(d domain) string {
	mark := func(ok bool, what string) string {
		if ok {
			return what + " ok"
		}
		return what + " pending"
	}
	return strings.Join([]string{
		mark(d.VerifyState == 2, "verification"),
		mark(d.MxState == 3 || d.MxState == 4, "MX"),
		mark(d.SpfState == 3, "SPF"),
		mark(d.DKIM.State == 4, "DKIM"),
		mark(d.DmarcState == 3 || d.DmarcState == 4, "DMARC"),
	}, ", ")
}

func (a *api) reconcile(ctx context.Context, want state, apply, prune bool) error {
	live, err := a.domains(ctx)
	if err != nil {
		return err
	}
	byName := map[string]domain{}
	for _, d := range live {
		byName[strings.ToLower(d.DomainName)] = d
	}
	addrs, err := a.c.GetAddresses(ctx)
	if err != nil {
		return err
	}
	byEmail := map[string]proton.Address{}
	for _, ad := range addrs {
		byEmail[strings.ToLower(ad.Email)] = ad
	}

	names := make([]string, 0, len(want.Domains))
	for n := range want.Domains {
		names = append(names, n)
	}
	sort.Strings(names)

	for _, name := range names {
		w := want.Domains[name]
		d, ok := byName[name]
		if !ok {
			fmt.Printf("+ domain   %s\n", name)
			if !apply {
				continue
			}
			var res struct{ Domain domain }
			if err := a.do(ctx, http.MethodPost, "/core/v4/domains", map[string]any{"Name": name, "AllowedForMail": true}, &res); err != nil {
				return err
			}
			d = res.Domain
		} else if d, err = a.refresh(ctx, d.ID); err != nil {
			return err
		}

		v, k := wantDNS(d)
		if w.Declared == nil || w.Declared.Verification != v || w.Declared.DkimID != k {
			// Not secret, so it is declared in git and applied by OpenTofu.
			fmt.Printf("! declare  identity.domains.%q.proton = { verification = %q; dkimId = %q; };\n", name, v, k)
		}
		fmt.Printf("  dns      %s: %s\n", name, good(d))
		verified := d.State == 1

		locals := make([]string, 0, len(w.Addresses))
		for l := range w.Addresses {
			locals = append(locals, l)
		}
		sort.Strings(locals)
		for _, local := range locals {
			email := local + "@" + name
			if ad, ok := byEmail[email]; ok {
				state := "enabled"
				if ad.Status != proton.AddressStatusEnabled {
					state = "disabled"
				}
				fmt.Printf("  address  %s (%s)\n", email, state)
				continue
			}
			if !verified {
				fmt.Printf("+ address  %s (once %s is verified)\n", email, name)
				continue
			}
			fmt.Printf("+ address  %s\n", email)
			if apply {
				ad, err := a.createAddress(ctx, local, name, w.Addresses[local])
				if err != nil {
					return fmt.Errorf("%s: %w", email, err)
				}
				byEmail[email] = ad
			}
		}

		if w.CatchAll != "" && verified {
			target, ok := byEmail[w.CatchAll+"@"+name]
			switch {
			case !ok:
				fmt.Printf("  catchall %s -> %s@%s (once it exists)\n", name, w.CatchAll, name)
			case d.CatchAll == target.ID:
				fmt.Printf("  catchall %s -> %s\n", name, target.Email)
			default:
				fmt.Printf("~ catchall %s -> %s\n", name, target.Email)
				if apply {
					if err := a.do(ctx, http.MethodPut, "/core/v4/domains/"+d.ID+"/catchall", map[string]any{"AddressID": target.ID}, nil); err != nil {
						return err
					}
				}
			}
		}

		// Addresses on a declared domain that the repo no longer declares.
		for email, ad := range byEmail {
			local, dom, _ := strings.Cut(email, "@")
			if dom != name || ad.Status != proton.AddressStatusEnabled {
				continue
			}
			if _, declared := w.Addresses[local]; declared {
				continue
			}
			if apply && prune {
				if err := a.c.DisableAddress(ctx, ad.ID); err != nil {
					return err
				}
				fmt.Printf("- disabled %s\n", email)
			} else {
				fmt.Printf("- disable  %s (not declared; apply --prune)\n", email)
			}
		}
	}
	return nil
}

// createAddress creates the address and its first key the way Proton's web
// client does (createAddressKeyV2): a random token is the key's passphrase,
// encrypted and signed with the user key, and the address's signed key list
// names the new key as primary.
func (a *api) createAddress(ctx context.Context, local, domainName, displayName string) (proton.Address, error) {
	body := map[string]any{"Local": local, "Domain": domainName, "DisplayName": displayName}
	// On a plan with an organization the address belongs to your member;
	// a plan without one has no members and takes none.
	var me struct{ Member struct{ ID string } }
	if err := a.do(ctx, http.MethodGet, "/core/v4/members/me", nil, &me); err == nil && me.Member.ID != "" {
		body["MemberID"] = me.Member.ID
	}
	var res struct{ Address proton.Address }
	if err := a.do(ctx, http.MethodPost, "/core/v4/addresses", body, &res); err != nil {
		return proton.Address{}, err
	}
	addr := res.Address

	raw := make([]byte, 32)
	if _, err := rand.Read(raw); err != nil {
		return addr, err
	}
	token := []byte(hex.EncodeToString(raw))

	key, err := crypto.GenerateKey(addr.Email, addr.Email, "x25519", 0)
	if err != nil {
		return addr, err
	}
	locked, err := key.Lock(token)
	if err != nil {
		return addr, err
	}
	armored, err := locked.Armor()
	if err != nil {
		return addr, err
	}

	msg := crypto.NewPlainMessage(token)
	enc, err := a.userKR.Encrypt(msg, nil)
	if err != nil {
		return addr, err
	}
	encArm, err := enc.GetArmored()
	if err != nil {
		return addr, err
	}
	sig, err := a.userKR.SignDetached(msg)
	if err != nil {
		return addr, err
	}
	sigArm, err := sig.GetArmored()
	if err != nil {
		return addr, err
	}

	kr, err := crypto.NewKeyRing(key)
	if err != nil {
		return addr, err
	}
	fp := key.GetFingerprint()
	sha := key.GetSHA256Fingerprints()
	skl, err := proton.NewKeyList(kr, []proton.KeyListEntry{{
		Fingerprint:        fp,
		SHA256Fingerprints: sha,
		Flags:              proton.KeyStateTrusted | proton.KeyStateActive,
		Primary:            true,
	}})
	if err != nil {
		return addr, err
	}
	if _, err := a.c.CreateAddressKey(ctx, proton.CreateAddressKeyReq{
		AddressID:     addr.ID,
		PrivateKey:    armored,
		Primary:       true,
		SignedKeyList: skl,
		Token:         encArm,
		Signature:     sigArm,
	}); err != nil {
		return addr, fmt.Errorf("creating its key: %w", err)
	}
	return addr, nil
}
