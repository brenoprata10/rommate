use std::future::Future;

use rand::{prelude::IndexedRandom, prelude::IteratorRandom, rng, seq::SliceRandom, RngExt};
use tauri::AppHandle;
use tokio::try_join;

use crate::{
    enums::{error::Error, suggestion_section_kind::SuggestionSectionKind},
    models::{rom::Rom, suggestion_section::SuggestionSection},
    services::{
        collection::CollectionService,
        platform::PlatformService,
        rom::{RomPagination, RomPayload, RomService},
    },
};

pub struct SuggestionSectionService {}

impl SuggestionSectionService {
    const LIMIT: u32 = 10;
    const SECTION_KINDS: [&'static str; 9] = [
        "favorite",
        "verified",
        "retroachievements",
        "platform",
        "collection",
        "company",
        "genre",
        "playedRelated",
        "favoriteRelated",
    ];

    pub async fn get_sections(app_handle: &AppHandle) -> Result<Vec<SuggestionSection>, Error> {
        let (
            favorite_section,
            verified_section,
            retroachievements_section,
            platform_section,
            collection_section,
            company_section,
            genre_section,
            played_related_section,
            favorite_related_section,
        ) = try_join!(
            Self::get_favorite_section(app_handle),
            Self::get_verified_section(app_handle),
            Self::get_retroachievements_section(app_handle),
            Self::get_platform_section(app_handle),
            Self::get_collection_section(app_handle),
            Self::get_company_section(app_handle),
            Self::get_genre_section(app_handle),
            Self::get_played_related_section(app_handle),
            Self::get_favorite_related_section(app_handle),
        )?;

        let sections: Vec<SuggestionSection> = vec![
            favorite_section,
            verified_section,
            retroachievements_section,
            played_related_section,
            platform_section,
            collection_section,
            company_section,
            favorite_related_section,
            genre_section,
        ]
        .into_iter()
        .filter(|section| !section.items.is_empty())
        .collect();

        Ok(sections)
    }

    pub async fn get_random_section(
        app_handle: &AppHandle,
        excluded_kinds: &[String],
    ) -> Result<Option<SuggestionSection>, Error> {
        let mut kinds: Vec<&str> = Self::SECTION_KINDS
            .into_iter()
            .filter(|kind| !excluded_kinds.iter().any(|excluded| excluded == kind))
            .collect();
        kinds.shuffle(&mut rng());

        for kind in kinds {
            let section = match kind {
                "collection" => Self::get_collection_section(app_handle).await?,
                "company" => Self::get_company_section(app_handle).await?,
                "favorite" => Self::get_favorite_section(app_handle).await?,
                "favoriteRelated" => Self::get_favorite_related_section(app_handle).await?,
                "genre" => Self::get_genre_section(app_handle).await?,
                "platform" => Self::get_platform_section(app_handle).await?,
                "playedRelated" => Self::get_played_related_section(app_handle).await?,
                "retroachievements" => Self::get_retroachievements_section(app_handle).await?,
                "verified" => Self::get_verified_section(app_handle).await?,
                _ => continue,
            };

            if !section.items.is_empty() {
                return Ok(Some(section));
            }
        }

        Ok(None)
    }

    pub async fn get_favorite_section(app_handle: &AppHandle) -> Result<SuggestionSection, Error> {
        let favorite_roms = Self::get_section_items(|pagination| {
            RomService::get_favorite_roms(app_handle, pagination)
        })
        .await?;

        Ok(SuggestionSection {
            items: favorite_roms,
            title: "Favorites".to_string(),
            kind: SuggestionSectionKind::Favorite,
        })
    }

    pub async fn get_verified_section(app_handle: &AppHandle) -> Result<SuggestionSection, Error> {
        let verified_roms = Self::get_section_items(|pagination| {
            RomService::get_verified_roms(app_handle, pagination)
        })
        .await?;

        Ok(SuggestionSection {
            items: verified_roms,
            title: "Hasheous Verified".to_string(),
            kind: SuggestionSectionKind::Verified,
        })
    }

    pub async fn get_retroachievements_section(
        app_handle: &AppHandle,
    ) -> Result<SuggestionSection, Error> {
        let retroachievements_roms = Self::get_section_items(|pagination| {
            RomService::get_retroachievement_roms(app_handle, pagination)
        })
        .await?;

        Ok(SuggestionSection {
            items: retroachievements_roms,
            title: "Retroachievements Supported".to_string(),
            kind: SuggestionSectionKind::Retroachievements,
        })
    }

    pub async fn get_platform_section(app_handle: &AppHandle) -> Result<SuggestionSection, Error> {
        let platforms = PlatformService::get_platforms(app_handle).await?;
        if platforms.is_empty() {
            return Ok(SuggestionSection {
                items: vec![],
                title: "".to_string(),
                kind: SuggestionSectionKind::Platform {
                    slug: "".to_string(),
                    is_unidentified: false,
                },
            });
        }
        let default_platform = platforms
            .first()
            .ok_or(Error::NotFound("Platforms are unavailable.".to_string()))?;
        let platform = platforms
            .choose(&mut rand::rng())
            .unwrap_or(default_platform);

        let platform_roms = Self::get_section_items(|pagination| {
            RomService::get_roms_by_platform_id(app_handle, platform.id.to_string(), pagination)
        })
        .await?;

        Ok(SuggestionSection {
            items: platform_roms,
            title: platform.name.to_string(),
            kind: SuggestionSectionKind::Platform {
                slug: platform.slug.clone(),
                is_unidentified: platform.is_unidentified,
            },
        })
    }

    pub async fn get_collection_section(
        app_handle: &AppHandle,
    ) -> Result<SuggestionSection, Error> {
        let collections = CollectionService::get_all(app_handle).await?;
        if collections.is_empty() {
            return Ok(SuggestionSection {
                items: vec![],
                title: "".to_string(),
                kind: SuggestionSectionKind::Collection,
            });
        }
        let default_collection = collections
            .first()
            .ok_or(Error::NotFound("Collections are unavailable.".to_string()))?;
        let collection = collections
            .choose(&mut rand::rng())
            .unwrap_or(default_collection);

        let collection_roms = Self::get_section_items(|pagination| {
            RomService::get_roms_by_collection_id(
                app_handle,
                collection.id.to_string(),
                collection.kind(),
                pagination,
            )
        })
        .await?;

        Ok(SuggestionSection {
            items: collection_roms,
            title: format!("{} Collection", collection.name),
            kind: SuggestionSectionKind::Collection,
        })
    }

    pub async fn get_genre_section(app_handle: &AppHandle) -> Result<SuggestionSection, Error> {
        let recently_added_roms = RomService::get_recently_added(app_handle).await?;
        let genres = recently_added_roms
            .items
            .into_iter()
            .flat_map(|rom| rom.metadatum.genres);
        let genre = genres
            .choose(&mut rand::rng())
            .unwrap_or("Action".to_string());
        let title = genre.to_string();

        let genre_roms = Self::get_section_items(move |pagination| {
            RomService::get_roms_by_genres(app_handle, vec![genre.clone()], pagination)
        })
        .await?;

        Ok(SuggestionSection {
            items: genre_roms,
            title,
            kind: SuggestionSectionKind::Genre,
        })
    }

    pub async fn get_company_section(app_handle: &AppHandle) -> Result<SuggestionSection, Error> {
        let recently_added_roms = RomService::get_recently_added(app_handle).await?;
        let companies: Vec<String> = recently_added_roms
            .items
            .into_iter()
            .flat_map(|rom| rom.metadatum.companies)
            .collect();
        if companies.is_empty() {
            return Ok(SuggestionSection {
                items: vec![],
                title: "".to_string(),
                kind: SuggestionSectionKind::Company,
            });
        }
        let company = companies
            .choose(&mut rand::rng())
            .ok_or(Error::NotFound("Cannot find company".to_string()))?;
        let title = format!("From {}", company);
        let company_roms = Self::get_section_items(|pagination| {
            RomService::get_roms_by_company(app_handle, company.to_string(), pagination)
        })
        .await?;

        Ok(SuggestionSection {
            items: company_roms,
            title,
            kind: SuggestionSectionKind::Company,
        })
    }

    pub async fn get_played_related_section(
        app_handle: &AppHandle,
    ) -> Result<SuggestionSection, Error> {
        let recently_played_roms = RomService::get_recently_played(app_handle).await?;
        if recently_played_roms.items.is_empty() {
            return Ok(SuggestionSection {
                items: vec![],
                title: "".to_string(),
                kind: SuggestionSectionKind::PlayedRelated,
            });
        }
        let default_rom = recently_played_roms
            .items
            .first()
            .ok_or(Error::NotFound("Failed to load related roms.".to_string()))?;
        let selected_rom = recently_played_roms
            .items
            .choose(&mut rand::rng())
            .unwrap_or(default_rom);
        let title = format!(
            "Because you played {}",
            selected_rom
                .name
                .as_deref()
                .unwrap_or(selected_rom.fs_name_no_ext.as_str())
        );

        let related_roms = Self::get_section_items(|pagination| {
            RomService::get_roms_by_genres(
                app_handle,
                selected_rom.metadatum.genres.clone(),
                pagination,
            )
        })
        .await?;

        Ok(SuggestionSection {
            items: related_roms,
            title,
            kind: SuggestionSectionKind::PlayedRelated,
        })
    }

    pub async fn get_favorite_related_section(
        app_handle: &AppHandle,
    ) -> Result<SuggestionSection, Error> {
        let favorite_roms = Self::get_section_items(|pagination| {
            RomService::get_favorite_roms(app_handle, pagination)
        })
        .await?;

        if favorite_roms.is_empty() {
            return Ok(SuggestionSection {
                items: vec![],
                title: "".to_string(),
                kind: SuggestionSectionKind::FavoriteRelated,
            });
        }
        let default_rom = favorite_roms
            .first()
            .ok_or(Error::NotFound("Failed to load favorite roms.".to_string()))?;
        let selected_rom = favorite_roms
            .choose(&mut rand::rng())
            .unwrap_or(default_rom);
        let title = format!(
            "Because you liked {}",
            selected_rom
                .name
                .as_deref()
                .unwrap_or(selected_rom.fs_name_no_ext.as_str())
        );

        let related_roms = Self::get_section_items(|pagination| {
            RomService::get_roms_by_genres(
                app_handle,
                selected_rom.metadatum.genres.clone(),
                pagination,
            )
        })
        .await?;

        Ok(SuggestionSection {
            items: related_roms,
            title,
            kind: SuggestionSectionKind::FavoriteRelated,
        })
    }

    pub async fn get_section_items<F, Fut>(get_items: F) -> Result<Vec<Rom>, Error>
    where
        F: Fn(RomPagination) -> Fut,
        Fut: Future<Output = Result<RomPayload, Error>>,
    {
        let rom_payload = get_items(RomPagination {
            limit: 1,
            offset: 0,
        })
        .await?;

        let random_offset = Self::get_random_offset(rom_payload.total);
        let roms_payload = get_items(RomPagination {
            limit: Self::LIMIT,
            offset: random_offset,
        })
        .await?;

        let mut roms = roms_payload.items;
        let mut rng = rng();

        // Randomize order output
        roms.shuffle(&mut rng);

        Ok(roms)
    }

    fn get_random_offset(total: u32) -> u32 {
        let max_offset = total.saturating_sub(Self::LIMIT);

        {
            let mut rng = rng();
            rng.random_range(0..=max_offset)
        }
    }
}
