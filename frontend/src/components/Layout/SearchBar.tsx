import { useRef, useState } from "react";
import { useQuery } from "@apollo/client";
import { useNavigate } from "react-router-dom";
import { SEARCH_USERS } from "../../graphql/queries";

export default function SearchBar() {
  const [query, setQuery] = useState("");
  const [open, setOpen] = useState(false);
  const navigate = useNavigate();
  const inputRef = useRef<HTMLInputElement>(null);

  const { data } = useQuery(SEARCH_USERS, {
    variables: { query },
    skip: query.trim().length < 2,
  });

  const results: { id: string; username: string; profilePicture?: string }[] =
    data?.searchUsers ?? [];

  function select(username: string) {
    setQuery("");
    setOpen(false);
    navigate(`/profile/${username}`);
  }

  return (
    <div className="search-container">
      <input
        ref={inputRef}
        className="search-input"
        placeholder="Search champions…"
        value={query}
        onChange={(e) => { setQuery(e.target.value); setOpen(true); }}
        onFocus={() => setOpen(true)}
        onBlur={() => setTimeout(() => setOpen(false), 150)}
        onKeyDown={(e) => { if (e.key === "Escape") { setOpen(false); inputRef.current?.blur(); } }}
      />
      {open && results.length > 0 && (
        <div className="search-dropdown">
          {results.map((u) => (
            <div key={u.id} className="search-result" onMouseDown={() => select(u.username)}>
              <img src={u.profilePicture ?? ""} alt={u.username} />
              <span>{u.username}</span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
