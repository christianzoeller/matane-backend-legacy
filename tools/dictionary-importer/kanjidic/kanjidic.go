package kanjidic

import "encoding/xml"

type File struct {
	XmlName    xml.Name    `json:"-" xml:"kanjidic2"`
	Header     Header      `json:"header" xml:"header"`
	Characters []Character `json:"kanji" xml:"character"`
}

type Header struct {
	XmlName         xml.Name `json:"-" xml:"header"`
	FileVersion     int      `json:"file_version" xml:"file_version"`
	DatabaseVersion string   `json:"database_version" xml:"database_version"`
	DateOfCreation  string   `json:"date_of_creation" xml:"date_of_creation"`
}

type Character struct {
	XmlName              xml.Name              `json:"-" xml:"character"`
	Id                   int                   `json:"id"`
	Literal              string                `json:"literal" xml:"literal"`
	CodePoints           []CodePoint           `json:"codepoints" xml:"codepoint>cp_value"`
	Radicals             []Radical             `json:"radicals" xml:"radical>rad_value"`
	Misc                 Misc                  `json:"misc" xml:"misc"`
	DictionaryReferences []DictionaryReference `json:"dictionary_references,omitempty" xml:"dic_number>dic_ref,omitempty"`
	QueryCodes           []QueryCode           `json:"query_codes,omitempty" xml:"query_code>q_code,omitempty"`
	ReadingMeaning       *ReadingMeaning       `json:"reading_meaning,omitempty" xml:"reading_meaning,omitempty"`
}

type CodePoint struct {
	Type  string `json:"code_point_type" xml:"cp_type,attr"`
	Value string `json:"code_point" xml:",innerxml"`
}

type Radical struct {
	Type string `json:"radical_type" xml:"rad_type,attr"`

	// This should always be an integer but cannot be declared as such due to
	// limitations of the XML parsing library.
	Value string `json:"radical" xml:",innerxml"`
}

type Misc struct {
	XmlName      xml.Name  `json:"-" xml:"misc"`
	Grade        *int      `json:"grade,omitempty" xml:"grade,omitempty"`
	StrokeCounts []int     `json:"stroke_counts" xml:"stroke_count"`
	Variants     []Variant `json:"variants,omitempty" xml:"variant,omitempty"`
	Frequency    *int      `json:"frequency,omitempty" xml:"freq,omitempty"`
	RadicalNames []string  `json:"radical_names,omitempty" xml:"rad_name,omitempty"`
	JlptLevel    *int      `json:"legacy_jlpt,omitempty" xml:"jlpt,omitempty"`
}

type Variant struct {
	Type    string `json:"variant_type" xml:"var_type,attr"`
	Variant string `json:"variant" xml:",innerxml"`
}

type DictionaryReference struct {
	Index      string `json:"dictionary_reference" xml:",innerxml"`
	Type       string `json:"dictionary" xml:"dr_type,attr"`
	MoroVolume *int   `json:"moro_volume,omitempty" xml:"m_vol,attr,omitempty"`
	MoroPage   *int   `json:"moro_page,omitempty" xml:"m_page,attr,omitempty"`
}

type QueryCode struct {
	Type                  string  `json:"query_code_type" xml:"qc_type,attr"`
	Value                 string  `json:"query_code" xml:",innerxml"`
	SkipMisclassification *string `json:"skip_misclassification,omitempty" xml:"skip_misclass,attr,omitempty"`
}

type ReadingMeaning struct {
	XmlName xml.Name              `json:"-" xml:"reading_meaning"`
	Groups  []ReadingMeaningGroup `json:"groups,omitempty" xml:"rmgroup,omitempty"`
	Nanori  []string              `json:"nanori,omitempty" xml:"nanori,omitempty"`
}

type ReadingMeaningGroup struct {
	XmlName  xml.Name  `json:"-" xml:"rmgroup"`
	Readings []Reading `json:"readings,omitempty" xml:"reading,omitempty"`
	Meanings []Meaning `json:"meanings,omitempty" xml:"meaning,omitempty"`
}

type Reading struct {
	Type  string `json:"reading_type" xml:"r_type,attr"`
	Value string `json:"reading" xml:",innerxml"`
}

type Meaning struct {
	Value        string  `json:"meaning" xml:",innerxml"`
	LanguageCode *string `json:"language_code,omitempty" xml:"m_lang,attr,omitempty"`
}
