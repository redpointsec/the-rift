import { useState } from "react";
import { useMutation } from "@apollo/client";
import { Link, useNavigate } from "react-router-dom";
import { REGISTER } from "../../graphql/mutations";

export default function Register() {
  const navigate = useNavigate();
  const [fields, setFields] = useState({ username: "", email: "", password: "" });
  const [error, setError] = useState("");

  const [register, { loading }] = useMutation(REGISTER, {
    onCompleted(data) {
      localStorage.setItem("auth_token", data.register.token);
      navigate("/");
    },
    onError(err) {
      setError(err.message);
    },
  });

  function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    setError("");
    register({ variables: { input: fields } });
  }

  return (
    <div className="auth-page">
      <div className="auth-card register-card">
        <h1 className="brand">The Rift</h1>
        <p className="section-title">Create Your Summoner Profile</p>

        <form className="auth-form" onSubmit={handleSubmit}>
          <input
            placeholder="Summoner name"
            value={fields.username}
            onChange={(e) => setFields({ ...fields, username: e.target.value })}
            required
            autoComplete="username"
          />
          <input
            type="email"
            placeholder="Email address"
            value={fields.email}
            onChange={(e) => setFields({ ...fields, email: e.target.value })}
            required
            autoComplete="email"
          />
          <input
            type="password"
            placeholder="Choose a password"
            value={fields.password}
            onChange={(e) => setFields({ ...fields, password: e.target.value })}
            required
            autoComplete="new-password"
          />
          {error && <p className="form-error">{error}</p>}
          <button type="submit" className="btn-primary" disabled={loading}>
            {loading ? "Entering the Rift…" : "Join The Rift"}
          </button>
          <p className="auth-switch">
            Already have an account? <Link to="/login">Log in</Link>
          </p>
        </form>
      </div>
    </div>
  );
}
