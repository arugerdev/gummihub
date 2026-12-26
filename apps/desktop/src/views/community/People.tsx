import { Search } from "lucide-react";
import { useState } from "react";
import { useText } from "../../i18n";
import { useAnswer } from "../../useCommunity";
import { Pending, PersonLink } from "./parts";

export function People() {
  const { t } = useText();
  const [text, setText] = useState("");
  const [words, setWords] = useState("");
  const { value, failure } = useAnswer("people", { do: "people", words });
  return (
    <>
      <p className="aside">{t.net.peopleNote}</p>
      <form
        className="toolbar"
        onSubmit={(event) => {
          event.preventDefault();
          setWords(text.trim());
        }}
      >
        <label className="grow with-icon">
          <span className="visually-hidden">{t.net.searchPeople}</span>
          <Search aria-hidden="true" />
          <input
            type="search"
            maxLength={60}
            placeholder={t.net.searchPeople}
            value={text}
            onChange={(event) => {
              setText(event.target.value);
            }}
          />
        </label>
        <button type="submit">{t.net.searchAction}</button>
      </form>
      {!value ? (
        <Pending failure={failure} />
      ) : value.length === 0 ? (
        <p className="empty">{t.net.nobody}</p>
      ) : (
        <ul className="rows">
          {value.map((person) => (
            <li key={person.handle} className="row">
              <PersonLink person={person} />
            </li>
          ))}
        </ul>
      )}
    </>
  );
}
