import { useState } from "react";
import { useMutation } from "@apollo/client";
import { Link, useNavigate } from "react-router-dom";
import { LOGIN } from "../../graphql/mutations";

export default function Login() {
  const navigate = useNavigate();
  const [fields, setFields] = useState({ username: "", password: "" });
  const [error, setError] = useState("");

  const [login, { loading }] = useMutation(LOGIN, {
    onCompleted(data) {
      localStorage.setItem("auth_token", data.login.token);
      navigate("/");
    },
    onError(err) {
      setError(err.message);
    },
  });

  function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    setError("");
    login({ variables: { input: fields } });
  }

  return (
    <div className="auth-page">
      <div className="auth-card">
        <h1 className="brand">SocialBook</h1>
        <form className="auth-form" onSubmit={handleSubmit}>
          <input
            placeholder="Username"
            value={fields.username}
            onChange={(e) => setFields({ ...fields, username: e.target.value })}
            required
            autoComplete="username"
          />
          <input
            type="password"
            placeholder="Password"
            value={fields.password}
            onChange={(e) => setFields({ ...fields, password: e.target.value })}
            required
            autoComplete="current-password"
          />
          {error && <p className="form-error">{error}</p>}
          <button type="submit" className="btn-primary" disabled={loading}>
            {loading ? "Logging in…" : "Log In"}
          </button>
          <hr />
          <Link to="/register" className="btn-secondary">
            Create new account
          </Link>
        </form>
      </div>
    </div>
  );
}
