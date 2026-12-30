import type { Text } from "./contract";

/** Leaving and calling: what has to be read first. */
export const LEAVE: Text = {
  es: "Si suena el detector de monóxido, o si alguien no despierta, se desmaya o tiene dolor de cabeza, mareos, náuseas, confusión o debilidad, o si sospechas que hay monóxido aunque nadie se sienta mal: salgan todos al aire libre y llamen al 131. Quien no pueda salir, que llame al 132 desde donde está. No se queden a apagar ni a ventilar.",
  en: "If the carbon monoxide alarm sounds, or if anyone will not wake up, passes out or has a headache, dizziness, nausea, confusion or weakness, or if you suspect carbon monoxide even though nobody feels ill: everyone get out into the open air and call 131. Anyone who cannot get out: call 132 from where you are. Do not stay to put anything out or to air the place.",
};

/** What comes once everyone is out. */
export const STAY_OUT: Text = {
  es: "No vuelvan a entrar hasta que los equipos de emergencia lo autoricen, ni enciendan el aparato hasta que un técnico lo revise.",
  en: "Do not go back in until the emergency services say you may, and do not light the appliance until a technician has checked it.",
};

/** The only thing said about symptoms, the engine's own words: everyone leaves first. */
export const SYMPTOMS: Text = { es: `${LEAVE.es} ${STAY_OUT.es}`, en: `${LEAVE.en} ${STAY_OUT.en}` };
