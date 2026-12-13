//! Block and item IDs for 1.21.1, generated from minecraft-data.
//!
//! BLOCK_STATES maps a block name to its default state ID. ITEM_BLOCKS maps an
//! item ID to the default state of the block it places. Regenerate from the
//! 1.21.1 blocks.json and items.json when the protocol changes.

/// (block name, default state ID), in registry order.
pub static BLOCK_STATES: &[(&str, u16)] = &[
    ("air", 0),
    ("stone", 1),
    ("granite", 2),
    ("polished_granite", 3),
    ("diorite", 4),
    ("polished_diorite", 5),
    ("andesite", 6),
    ("polished_andesite", 7),
    ("grass_block", 9),
    ("dirt", 10),
    ("coarse_dirt", 11),
    ("podzol", 13),
    ("cobblestone", 14),
    ("oak_planks", 15),
    ("spruce_planks", 16),
    ("birch_planks", 17),
    ("jungle_planks", 18),
    ("acacia_planks", 19),
    ("cherry_planks", 20),
    ("dark_oak_planks", 21),
    ("mangrove_planks", 22),
    ("bamboo_planks", 23),
    ("bamboo_mosaic", 24),
    ("oak_sapling", 25),
    ("spruce_sapling", 27),
    ("birch_sapling", 29),
    ("jungle_sapling", 31),
    ("acacia_sapling", 33),
    ("cherry_sapling", 35),
    ("dark_oak_sapling", 37),
    ("mangrove_propagule", 44),
    ("bedrock", 79),
    ("water", 80),
    ("lava", 96),
    ("sand", 112),
    ("suspicious_sand", 113),
    ("red_sand", 117),
    ("gravel", 118),
    ("suspicious_gravel", 119),
    ("gold_ore", 123),
    ("deepslate_gold_ore", 124),
    ("iron_ore", 125),
    ("deepslate_iron_ore", 126),
    ("coal_ore", 127),
    ("deepslate_coal_ore", 128),
    ("nether_gold_ore", 129),
    ("oak_log", 131),
    ("spruce_log", 134),
    ("birch_log", 137),
    ("jungle_log", 140),
    ("acacia_log", 143),
    ("cherry_log", 146),
    ("dark_oak_log", 149),
    ("mangrove_log", 152),
    ("mangrove_roots", 155),
    ("muddy_mangrove_roots", 157),
    ("bamboo_block", 160),
    ("stripped_spruce_log", 163),
    ("stripped_birch_log", 166),
    ("stripped_jungle_log", 169),
    ("stripped_acacia_log", 172),
    ("stripped_cherry_log", 175),
    ("stripped_dark_oak_log", 178),
    ("stripped_oak_log", 181),
    ("stripped_mangrove_log", 184),
    ("stripped_bamboo_block", 187),
    ("oak_wood", 190),
    ("spruce_wood", 193),
    ("birch_wood", 196),
    ("jungle_wood", 199),
    ("acacia_wood", 202),
    ("cherry_wood", 205),
    ("dark_oak_wood", 208),
    ("mangrove_wood", 211),
    ("stripped_oak_wood", 214),
    ("stripped_spruce_wood", 217),
    ("stripped_birch_wood", 220),
    ("stripped_jungle_wood", 223),
    ("stripped_acacia_wood", 226),
    ("stripped_cherry_wood", 229),
    ("stripped_dark_oak_wood", 232),
    ("stripped_mangrove_wood", 235),
    ("oak_leaves", 264),
    ("spruce_leaves", 292),
    ("birch_leaves", 320),
    ("jungle_leaves", 348),
    ("acacia_leaves", 376),
    ("cherry_leaves", 404),
    ("dark_oak_leaves", 432),
    ("mangrove_leaves", 460),
    ("azalea_leaves", 488),
    ("flowering_azalea_leaves", 516),
    ("sponge", 517),
    ("wet_sponge", 518),
    ("glass", 519),
    ("lapis_ore", 520),
    ("deepslate_lapis_ore", 521),
    ("lapis_block", 522),
    ("dispenser", 524),
    ("sandstone", 535),
    ("chiseled_sandstone", 536),
    ("cut_sandstone", 537),
    ("note_block", 539),
    ("white_bed", 1691),
    ("orange_bed", 1707),
    ("magenta_bed", 1723),
    ("light_blue_bed", 1739),
    ("yellow_bed", 1755),
    ("lime_bed", 1771),
    ("pink_bed", 1787),
    ("gray_bed", 1803),
    ("light_gray_bed", 1819),
    ("cyan_bed", 1835),
    ("purple_bed", 1851),
    ("blue_bed", 1867),
    ("brown_bed", 1883),
    ("green_bed", 1899),
    ("red_bed", 1915),
    ("black_bed", 1931),
    ("powered_rail", 1957),
    ("detector_rail", 1981),
    ("sticky_piston", 1998),
    ("cobweb", 2004),
    ("short_grass", 2005),
    ("fern", 2006),
    ("dead_bush", 2007),
    ("seagrass", 2008),
    ("tall_seagrass", 2010),
    ("piston", 2017),
    ("piston_head", 2025),
    ("white_wool", 2047),
    ("orange_wool", 2048),
    ("magenta_wool", 2049),
    ("light_blue_wool", 2050),
    ("yellow_wool", 2051),
    ("lime_wool", 2052),
    ("pink_wool", 2053),
    ("gray_wool", 2054),
    ("light_gray_wool", 2055),
    ("cyan_wool", 2056),
    ("purple_wool", 2057),
    ("blue_wool", 2058),
    ("brown_wool", 2059),
    ("green_wool", 2060),
    ("red_wool", 2061),
    ("black_wool", 2062),
    ("moving_piston", 2063),
    ("dandelion", 2075),
    ("torchflower", 2076),
    ("poppy", 2077),
    ("blue_orchid", 2078),
    ("allium", 2079),
    ("azure_bluet", 2080),
    ("red_tulip", 2081),
    ("orange_tulip", 2082),
    ("white_tulip", 2083),
    ("pink_tulip", 2084),
    ("oxeye_daisy", 2085),
    ("cornflower", 2086),
    ("wither_rose", 2087),
    ("lily_of_the_valley", 2088),
    ("brown_mushroom", 2089),
    ("red_mushroom", 2090),
    ("gold_block", 2091),
    ("iron_block", 2092),
    ("bricks", 2093),
    ("tnt", 2095),
    ("bookshelf", 2096),
    ("chiseled_bookshelf", 2160),
    ("mossy_cobblestone", 2353),
    ("obsidian", 2354),
    ("torch", 2355),
    ("wall_torch", 2356),
    ("fire", 2391),
    ("soul_fire", 2872),
    ("spawner", 2873),
    ("oak_stairs", 2885),
    ("chest", 2955),
    ("redstone_wire", 4138),
    ("diamond_ore", 4274),
    ("deepslate_diamond_ore", 4275),
    ("diamond_block", 4276),
    ("crafting_table", 4277),
    ("wheat", 4278),
    ("farmland", 4286),
    ("furnace", 4295),
    ("oak_sign", 4303),
    ("spruce_sign", 4335),
    ("birch_sign", 4367),
    ("acacia_sign", 4399),
    ("cherry_sign", 4431),
    ("jungle_sign", 4463),
    ("dark_oak_sign", 4495),
    ("mangrove_sign", 4527),
    ("bamboo_sign", 4559),
    ("oak_door", 4601),
    ("ladder", 4655),
    ("rail", 4663),
    ("cobblestone_stairs", 4693),
    ("oak_wall_sign", 4763),
    ("spruce_wall_sign", 4771),
    ("birch_wall_sign", 4779),
    ("acacia_wall_sign", 4787),
    ("cherry_wall_sign", 4795),
    ("jungle_wall_sign", 4803),
    ("dark_oak_wall_sign", 4811),
    ("mangrove_wall_sign", 4819),
    ("bamboo_wall_sign", 4827),
    ("oak_hanging_sign", 4867),
    ("spruce_hanging_sign", 4931),
    ("birch_hanging_sign", 4995),
    ("acacia_hanging_sign", 5059),
    ("cherry_hanging_sign", 5123),
    ("jungle_hanging_sign", 5187),
    ("dark_oak_hanging_sign", 5251),
    ("crimson_hanging_sign", 5315),
    ("warped_hanging_sign", 5379),
    ("mangrove_hanging_sign", 5443),
    ("bamboo_hanging_sign", 5507),
    ("oak_wall_hanging_sign", 5539),
    ("spruce_wall_hanging_sign", 5547),
    ("birch_wall_hanging_sign", 5555),
    ("acacia_wall_hanging_sign", 5563),
    ("cherry_wall_hanging_sign", 5571),
    ("jungle_wall_hanging_sign", 5579),
    ("dark_oak_wall_hanging_sign", 5587),
    ("mangrove_wall_hanging_sign", 5595),
    ("crimson_wall_hanging_sign", 5603),
    ("warped_wall_hanging_sign", 5611),
    ("bamboo_wall_hanging_sign", 5619),
    ("lever", 5635),
    ("stone_pressure_plate", 5651),
    ("iron_door", 5663),
    ("oak_pressure_plate", 5717),
    ("spruce_pressure_plate", 5719),
    ("birch_pressure_plate", 5721),
    ("jungle_pressure_plate", 5723),
    ("acacia_pressure_plate", 5725),
    ("cherry_pressure_plate", 5727),
    ("dark_oak_pressure_plate", 5729),
    ("mangrove_pressure_plate", 5731),
    ("bamboo_pressure_plate", 5733),
    ("redstone_ore", 5735),
    ("deepslate_redstone_ore", 5737),
    ("redstone_torch", 5738),
    ("redstone_wall_torch", 5740),
    ("stone_button", 5757),
    ("snow", 5772),
    ("ice", 5780),
    ("snow_block", 5781),
    ("cactus", 5782),
    ("clay", 5798),
    ("sugar_cane", 5799),
    ("jukebox", 5816),
    ("oak_fence", 5848),
    ("netherrack", 5849),
    ("soul_sand", 5850),
    ("soul_soil", 5851),
    ("basalt", 5853),
    ("polished_basalt", 5856),
    ("soul_torch", 5858),
    ("soul_wall_torch", 5859),
    ("glowstone", 5863),
    ("nether_portal", 5864),
    ("carved_pumpkin", 5866),
    ("jack_o_lantern", 5870),
    ("cake", 5874),
    ("repeater", 5884),
    ("white_stained_glass", 5945),
    ("orange_stained_glass", 5946),
    ("magenta_stained_glass", 5947),
    ("light_blue_stained_glass", 5948),
    ("yellow_stained_glass", 5949),
    ("lime_stained_glass", 5950),
    ("pink_stained_glass", 5951),
    ("gray_stained_glass", 5952),
    ("light_gray_stained_glass", 5953),
    ("cyan_stained_glass", 5954),
    ("purple_stained_glass", 5955),
    ("blue_stained_glass", 5956),
    ("brown_stained_glass", 5957),
    ("green_stained_glass", 5958),
    ("red_stained_glass", 5959),
    ("black_stained_glass", 5960),
    ("oak_trapdoor", 5976),
    ("spruce_trapdoor", 6040),
    ("birch_trapdoor", 6104),
    ("jungle_trapdoor", 6168),
    ("acacia_trapdoor", 6232),
    ("cherry_trapdoor", 6296),
    ("dark_oak_trapdoor", 6360),
    ("mangrove_trapdoor", 6424),
    ("bamboo_trapdoor", 6488),
    ("stone_bricks", 6537),
    ("mossy_stone_bricks", 6538),
    ("cracked_stone_bricks", 6539),
    ("chiseled_stone_bricks", 6540),
    ("packed_mud", 6541),
    ("mud_bricks", 6542),
    ("infested_stone", 6543),
    ("infested_cobblestone", 6544),
    ("infested_stone_bricks", 6545),
    ("infested_mossy_stone_bricks", 6546),
    ("infested_cracked_stone_bricks", 6547),
    ("infested_chiseled_stone_bricks", 6548),
    ("brown_mushroom_block", 6549),
    ("red_mushroom_block", 6613),
    ("mushroom_stem", 6677),
    ("iron_bars", 6772),
    ("chain", 6776),
    ("glass_pane", 6810),
    ("pumpkin", 6811),
    ("melon", 6812),
    ("attached_pumpkin_stem", 6813),
    ("attached_melon_stem", 6817),
    ("pumpkin_stem", 6821),
    ("melon_stem", 6829),
    ("vine", 6868),
    ("glow_lichen", 6996),
    ("oak_fence_gate", 7004),
    ("brick_stairs", 7040),
    ("stone_brick_stairs", 7120),
    ("mud_brick_stairs", 7200),
    ("mycelium", 7270),
    ("lily_pad", 7271),
    ("nether_bricks", 7272),
    ("nether_brick_fence", 7304),
    ("nether_brick_stairs", 7316),
    ("nether_wart", 7385),
    ("enchanting_table", 7389),
    ("brewing_stand", 7397),
    ("cauldron", 7398),
    ("water_cauldron", 7399),
    ("lava_cauldron", 7402),
    ("powder_snow_cauldron", 7403),
    ("end_portal", 7406),
    ("end_portal_frame", 7411),
    ("end_stone", 7415),
    ("dragon_egg", 7416),
    ("redstone_lamp", 7418),
    ("cocoa", 7419),
    ("sandstone_stairs", 7442),
    ("emerald_ore", 7511),
    ("deepslate_emerald_ore", 7512),
    ("ender_chest", 7514),
    ("tripwire_hook", 7530),
    ("tripwire", 7664),
    ("emerald_block", 7665),
    ("spruce_stairs", 7677),
    ("birch_stairs", 7757),
    ("jungle_stairs", 7837),
    ("command_block", 7912),
    ("beacon", 7918),
    ("cobblestone_wall", 7922),
    ("mossy_cobblestone_wall", 8246),
    ("flower_pot", 8567),
    ("potted_torchflower", 8568),
    ("potted_oak_sapling", 8569),
    ("potted_spruce_sapling", 8570),
    ("potted_birch_sapling", 8571),
    ("potted_jungle_sapling", 8572),
    ("potted_acacia_sapling", 8573),
    ("potted_cherry_sapling", 8574),
    ("potted_dark_oak_sapling", 8575),
    ("potted_mangrove_propagule", 8576),
    ("potted_fern", 8577),
    ("potted_dandelion", 8578),
    ("potted_poppy", 8579),
    ("potted_blue_orchid", 8580),
    ("potted_allium", 8581),
    ("potted_azure_bluet", 8582),
    ("potted_red_tulip", 8583),
    ("potted_orange_tulip", 8584),
    ("potted_white_tulip", 8585),
    ("potted_pink_tulip", 8586),
    ("potted_oxeye_daisy", 8587),
    ("potted_cornflower", 8588),
    ("potted_lily_of_the_valley", 8589),
    ("potted_wither_rose", 8590),
    ("potted_red_mushroom", 8591),
    ("potted_brown_mushroom", 8592),
    ("potted_dead_bush", 8593),
    ("potted_cactus", 8594),
    ("carrots", 8595),
    ("potatoes", 8603),
    ("oak_button", 8620),
    ("spruce_button", 8644),
    ("birch_button", 8668),
    ("jungle_button", 8692),
    ("acacia_button", 8716),
    ("cherry_button", 8740),
    ("dark_oak_button", 8764),
    ("mangrove_button", 8788),
    ("bamboo_button", 8812),
    ("skeleton_skull", 8843),
    ("skeleton_wall_skull", 8860),
    ("wither_skeleton_skull", 8883),
    ("wither_skeleton_wall_skull", 8900),
    ("zombie_head", 8923),
    ("zombie_wall_head", 8940),
    ("player_head", 8963),
    ("player_wall_head", 8980),
    ("creeper_head", 9003),
    ("creeper_wall_head", 9020),
    ("dragon_head", 9043),
    ("dragon_wall_head", 9060),
    ("piglin_head", 9083),
    ("piglin_wall_head", 9100),
    ("anvil", 9107),
    ("chipped_anvil", 9111),
    ("damaged_anvil", 9115),
    ("trapped_chest", 9120),
    ("light_weighted_pressure_plate", 9143),
    ("heavy_weighted_pressure_plate", 9159),
    ("comparator", 9176),
    ("daylight_detector", 9207),
    ("redstone_block", 9223),
    ("nether_quartz_ore", 9224),
    ("hopper", 9225),
    ("quartz_block", 9235),
    ("chiseled_quartz_block", 9236),
    ("quartz_pillar", 9238),
    ("quartz_stairs", 9251),
    ("activator_rail", 9333),
    ("dropper", 9345),
    ("white_terracotta", 9356),
    ("orange_terracotta", 9357),
    ("magenta_terracotta", 9358),
    ("light_blue_terracotta", 9359),
    ("yellow_terracotta", 9360),
    ("lime_terracotta", 9361),
    ("pink_terracotta", 9362),
    ("gray_terracotta", 9363),
    ("light_gray_terracotta", 9364),
    ("cyan_terracotta", 9365),
    ("purple_terracotta", 9366),
    ("blue_terracotta", 9367),
    ("brown_terracotta", 9368),
    ("green_terracotta", 9369),
    ("red_terracotta", 9370),
    ("black_terracotta", 9371),
    ("white_stained_glass_pane", 9403),
    ("orange_stained_glass_pane", 9435),
    ("magenta_stained_glass_pane", 9467),
    ("light_blue_stained_glass_pane", 9499),
    ("yellow_stained_glass_pane", 9531),
    ("lime_stained_glass_pane", 9563),
    ("pink_stained_glass_pane", 9595),
    ("gray_stained_glass_pane", 9627),
    ("light_gray_stained_glass_pane", 9659),
    ("cyan_stained_glass_pane", 9691),
    ("purple_stained_glass_pane", 9723),
    ("blue_stained_glass_pane", 9755),
    ("brown_stained_glass_pane", 9787),
    ("green_stained_glass_pane", 9819),
    ("red_stained_glass_pane", 9851),
    ("black_stained_glass_pane", 9883),
    ("acacia_stairs", 9895),
    ("cherry_stairs", 9975),
    ("dark_oak_stairs", 10055),
    ("mangrove_stairs", 10135),
    ("bamboo_stairs", 10215),
    ("bamboo_mosaic_stairs", 10295),
    ("slime_block", 10364),
    ("barrier", 10366),
    ("light", 10398),
    ("iron_trapdoor", 10414),
    ("prismarine", 10463),
    ("prismarine_bricks", 10464),
    ("dark_prismarine", 10465),
    ("prismarine_stairs", 10477),
    ("prismarine_brick_stairs", 10557),
    ("dark_prismarine_stairs", 10637),
    ("prismarine_slab", 10709),
    ("prismarine_brick_slab", 10715),
    ("dark_prismarine_slab", 10721),
    ("sea_lantern", 10724),
    ("hay_block", 10726),
    ("white_carpet", 10728),
    ("orange_carpet", 10729),
    ("magenta_carpet", 10730),
    ("light_blue_carpet", 10731),
    ("yellow_carpet", 10732),
    ("lime_carpet", 10733),
    ("pink_carpet", 10734),
    ("gray_carpet", 10735),
    ("light_gray_carpet", 10736),
    ("cyan_carpet", 10737),
    ("purple_carpet", 10738),
    ("blue_carpet", 10739),
    ("brown_carpet", 10740),
    ("green_carpet", 10741),
    ("red_carpet", 10742),
    ("black_carpet", 10743),
    ("terracotta", 10744),
    ("coal_block", 10745),
    ("packed_ice", 10746),
    ("sunflower", 10748),
    ("lilac", 10750),
    ("rose_bush", 10752),
    ("peony", 10754),
    ("tall_grass", 10756),
    ("large_fern", 10758),
    ("white_banner", 10759),
    ("orange_banner", 10775),
    ("magenta_banner", 10791),
    ("light_blue_banner", 10807),
    ("yellow_banner", 10823),
    ("lime_banner", 10839),
    ("pink_banner", 10855),
    ("gray_banner", 10871),
    ("light_gray_banner", 10887),
    ("cyan_banner", 10903),
    ("purple_banner", 10919),
    ("blue_banner", 10935),
    ("brown_banner", 10951),
    ("green_banner", 10967),
    ("red_banner", 10983),
    ("black_banner", 10999),
    ("white_wall_banner", 11015),
    ("orange_wall_banner", 11019),
    ("magenta_wall_banner", 11023),
    ("light_blue_wall_banner", 11027),
    ("yellow_wall_banner", 11031),
    ("lime_wall_banner", 11035),
    ("pink_wall_banner", 11039),
    ("gray_wall_banner", 11043),
    ("light_gray_wall_banner", 11047),
    ("cyan_wall_banner", 11051),
    ("purple_wall_banner", 11055),
    ("blue_wall_banner", 11059),
    ("brown_wall_banner", 11063),
    ("green_wall_banner", 11067),
    ("red_wall_banner", 11071),
    ("black_wall_banner", 11075),
    ("red_sandstone", 11079),
    ("chiseled_red_sandstone", 11080),
    ("cut_red_sandstone", 11081),
    ("red_sandstone_stairs", 11093),
    ("oak_slab", 11165),
    ("spruce_slab", 11171),
    ("birch_slab", 11177),
    ("jungle_slab", 11183),
    ("acacia_slab", 11189),
    ("cherry_slab", 11195),
    ("dark_oak_slab", 11201),
    ("mangrove_slab", 11207),
    ("bamboo_slab", 11213),
    ("bamboo_mosaic_slab", 11219),
    ("stone_slab", 11225),
    ("smooth_stone_slab", 11231),
    ("sandstone_slab", 11237),
    ("cut_sandstone_slab", 11243),
    ("petrified_oak_slab", 11249),
    ("cobblestone_slab", 11255),
    ("brick_slab", 11261),
    ("stone_brick_slab", 11267),
    ("mud_brick_slab", 11273),
    ("nether_brick_slab", 11279),
    ("quartz_slab", 11285),
    ("red_sandstone_slab", 11291),
    ("cut_red_sandstone_slab", 11297),
    ("purpur_slab", 11303),
    ("smooth_stone", 11306),
    ("smooth_sandstone", 11307),
    ("smooth_quartz", 11308),
    ("smooth_red_sandstone", 11309),
    ("spruce_fence_gate", 11317),
    ("birch_fence_gate", 11349),
    ("jungle_fence_gate", 11381),
    ("acacia_fence_gate", 11413),
    ("cherry_fence_gate", 11445),
    ("dark_oak_fence_gate", 11477),
    ("mangrove_fence_gate", 11509),
    ("bamboo_fence_gate", 11541),
    ("spruce_fence", 11597),
    ("birch_fence", 11629),
    ("jungle_fence", 11661),
    ("acacia_fence", 11693),
    ("cherry_fence", 11725),
    ("dark_oak_fence", 11757),
    ("mangrove_fence", 11789),
    ("bamboo_fence", 11821),
    ("spruce_door", 11833),
    ("birch_door", 11897),
    ("jungle_door", 11961),
    ("acacia_door", 12025),
    ("cherry_door", 12089),
    ("dark_oak_door", 12153),
    ("mangrove_door", 12217),
    ("bamboo_door", 12281),
    ("end_rod", 12338),
    ("chorus_plant", 12403),
    ("chorus_flower", 12404),
    ("purpur_block", 12410),
    ("purpur_pillar", 12412),
    ("purpur_stairs", 12425),
    ("end_stone_bricks", 12494),
    ("torchflower_crop", 12495),
    ("pitcher_crop", 12498),
    ("pitcher_plant", 12508),
    ("beetroots", 12509),
    ("dirt_path", 12513),
    ("end_gateway", 12514),
    ("repeating_command_block", 12521),
    ("chain_command_block", 12533),
    ("frosted_ice", 12539),
    ("magma_block", 12543),
    ("nether_wart_block", 12544),
    ("red_nether_bricks", 12545),
    ("bone_block", 12547),
    ("structure_void", 12549),
    ("observer", 12555),
    ("shulker_box", 12566),
    ("white_shulker_box", 12572),
    ("orange_shulker_box", 12578),
    ("magenta_shulker_box", 12584),
    ("light_blue_shulker_box", 12590),
    ("yellow_shulker_box", 12596),
    ("lime_shulker_box", 12602),
    ("pink_shulker_box", 12608),
    ("gray_shulker_box", 12614),
    ("light_gray_shulker_box", 12620),
    ("cyan_shulker_box", 12626),
    ("purple_shulker_box", 12632),
    ("blue_shulker_box", 12638),
    ("brown_shulker_box", 12644),
    ("green_shulker_box", 12650),
    ("red_shulker_box", 12656),
    ("black_shulker_box", 12662),
    ("white_glazed_terracotta", 12664),
    ("orange_glazed_terracotta", 12668),
    ("magenta_glazed_terracotta", 12672),
    ("light_blue_glazed_terracotta", 12676),
    ("yellow_glazed_terracotta", 12680),
    ("lime_glazed_terracotta", 12684),
    ("pink_glazed_terracotta", 12688),
    ("gray_glazed_terracotta", 12692),
    ("light_gray_glazed_terracotta", 12696),
    ("cyan_glazed_terracotta", 12700),
    ("purple_glazed_terracotta", 12704),
    ("blue_glazed_terracotta", 12708),
    ("brown_glazed_terracotta", 12712),
    ("green_glazed_terracotta", 12716),
    ("red_glazed_terracotta", 12720),
    ("black_glazed_terracotta", 12724),
    ("white_concrete", 12728),
    ("orange_concrete", 12729),
    ("magenta_concrete", 12730),
    ("light_blue_concrete", 12731),
    ("yellow_concrete", 12732),
    ("lime_concrete", 12733),
    ("pink_concrete", 12734),
    ("gray_concrete", 12735),
    ("light_gray_concrete", 12736),
    ("cyan_concrete", 12737),
    ("purple_concrete", 12738),
    ("blue_concrete", 12739),
    ("brown_concrete", 12740),
    ("green_concrete", 12741),
    ("red_concrete", 12742),
    ("black_concrete", 12743),
    ("white_concrete_powder", 12744),
    ("orange_concrete_powder", 12745),
    ("magenta_concrete_powder", 12746),
    ("light_blue_concrete_powder", 12747),
    ("yellow_concrete_powder", 12748),
    ("lime_concrete_powder", 12749),
    ("pink_concrete_powder", 12750),
    ("gray_concrete_powder", 12751),
    ("light_gray_concrete_powder", 12752),
    ("cyan_concrete_powder", 12753),
    ("purple_concrete_powder", 12754),
    ("blue_concrete_powder", 12755),
    ("brown_concrete_powder", 12756),
    ("green_concrete_powder", 12757),
    ("red_concrete_powder", 12758),
    ("black_concrete_powder", 12759),
    ("kelp", 12760),
    ("kelp_plant", 12786),
    ("dried_kelp_block", 12787),
    ("turtle_egg", 12788),
    ("sniffer_egg", 12800),
    ("dead_tube_coral_block", 12803),
    ("dead_brain_coral_block", 12804),
    ("dead_bubble_coral_block", 12805),
    ("dead_fire_coral_block", 12806),
    ("dead_horn_coral_block", 12807),
    ("tube_coral_block", 12808),
    ("brain_coral_block", 12809),
    ("bubble_coral_block", 12810),
    ("fire_coral_block", 12811),
    ("horn_coral_block", 12812),
    ("dead_tube_coral", 12813),
    ("dead_brain_coral", 12815),
    ("dead_bubble_coral", 12817),
    ("dead_fire_coral", 12819),
    ("dead_horn_coral", 12821),
    ("tube_coral", 12823),
    ("brain_coral", 12825),
    ("bubble_coral", 12827),
    ("fire_coral", 12829),
    ("horn_coral", 12831),
    ("dead_tube_coral_fan", 12833),
    ("dead_brain_coral_fan", 12835),
    ("dead_bubble_coral_fan", 12837),
    ("dead_fire_coral_fan", 12839),
    ("dead_horn_coral_fan", 12841),
    ("tube_coral_fan", 12843),
    ("brain_coral_fan", 12845),
    ("bubble_coral_fan", 12847),
    ("fire_coral_fan", 12849),
    ("horn_coral_fan", 12851),
    ("dead_tube_coral_wall_fan", 12853),
    ("dead_brain_coral_wall_fan", 12861),
    ("dead_bubble_coral_wall_fan", 12869),
    ("dead_fire_coral_wall_fan", 12877),
    ("dead_horn_coral_wall_fan", 12885),
    ("tube_coral_wall_fan", 12893),
    ("brain_coral_wall_fan", 12901),
    ("bubble_coral_wall_fan", 12909),
    ("fire_coral_wall_fan", 12917),
    ("horn_coral_wall_fan", 12925),
    ("sea_pickle", 12933),
    ("blue_ice", 12941),
    ("conduit", 12942),
    ("bamboo_sapling", 12944),
    ("bamboo", 12945),
    ("potted_bamboo", 12957),
    ("void_air", 12958),
    ("cave_air", 12959),
    ("bubble_column", 12960),
    ("polished_granite_stairs", 12973),
    ("smooth_red_sandstone_stairs", 13053),
    ("mossy_stone_brick_stairs", 13133),
    ("polished_diorite_stairs", 13213),
    ("mossy_cobblestone_stairs", 13293),
    ("end_stone_brick_stairs", 13373),
    ("stone_stairs", 13453),
    ("smooth_sandstone_stairs", 13533),
    ("smooth_quartz_stairs", 13613),
    ("granite_stairs", 13693),
    ("andesite_stairs", 13773),
    ("red_nether_brick_stairs", 13853),
    ("polished_andesite_stairs", 13933),
    ("diorite_stairs", 14013),
    ("polished_granite_slab", 14085),
    ("smooth_red_sandstone_slab", 14091),
    ("mossy_stone_brick_slab", 14097),
    ("polished_diorite_slab", 14103),
    ("mossy_cobblestone_slab", 14109),
    ("end_stone_brick_slab", 14115),
    ("smooth_sandstone_slab", 14121),
    ("smooth_quartz_slab", 14127),
    ("granite_slab", 14133),
    ("andesite_slab", 14139),
    ("red_nether_brick_slab", 14145),
    ("polished_andesite_slab", 14151),
    ("diorite_slab", 14157),
    ("brick_wall", 14163),
    ("prismarine_wall", 14487),
    ("red_sandstone_wall", 14811),
    ("mossy_stone_brick_wall", 15135),
    ("granite_wall", 15459),
    ("stone_brick_wall", 15783),
    ("mud_brick_wall", 16107),
    ("nether_brick_wall", 16431),
    ("andesite_wall", 16755),
    ("red_nether_brick_wall", 17079),
    ("sandstone_wall", 17403),
    ("end_stone_brick_wall", 17727),
    ("diorite_wall", 18051),
    ("scaffolding", 18403),
    ("loom", 18404),
    ("barrel", 18409),
    ("smoker", 18421),
    ("blast_furnace", 18429),
    ("cartography_table", 18436),
    ("fletching_table", 18437),
    ("grindstone", 18442),
    ("lectern", 18453),
    ("smithing_table", 18466),
    ("stonecutter", 18467),
    ("bell", 18472),
    ("lantern", 18506),
    ("soul_lantern", 18510),
    ("campfire", 18514),
    ("soul_campfire", 18546),
    ("sweet_berry_bush", 18575),
    ("warped_stem", 18580),
    ("stripped_warped_stem", 18583),
    ("warped_hyphae", 18586),
    ("stripped_warped_hyphae", 18589),
    ("warped_nylium", 18591),
    ("warped_fungus", 18592),
    ("warped_wart_block", 18593),
    ("warped_roots", 18594),
    ("nether_sprouts", 18595),
    ("crimson_stem", 18597),
    ("stripped_crimson_stem", 18600),
    ("crimson_hyphae", 18603),
    ("stripped_crimson_hyphae", 18606),
    ("crimson_nylium", 18608),
    ("crimson_fungus", 18609),
    ("shroomlight", 18610),
    ("weeping_vines", 18611),
    ("weeping_vines_plant", 18637),
    ("twisting_vines", 18638),
    ("twisting_vines_plant", 18664),
    ("crimson_roots", 18665),
    ("crimson_planks", 18666),
    ("warped_planks", 18667),
    ("crimson_slab", 18671),
    ("warped_slab", 18677),
    ("crimson_pressure_plate", 18681),
    ("warped_pressure_plate", 18683),
    ("crimson_fence", 18715),
    ("warped_fence", 18747),
    ("crimson_trapdoor", 18763),
    ("warped_trapdoor", 18827),
    ("crimson_fence_gate", 18883),
    ("warped_fence_gate", 18915),
    ("crimson_stairs", 18951),
    ("warped_stairs", 19031),
    ("crimson_button", 19109),
    ("warped_button", 19133),
    ("crimson_door", 19159),
    ("warped_door", 19223),
    ("crimson_sign", 19277),
    ("warped_sign", 19309),
    ("crimson_wall_sign", 19341),
    ("warped_wall_sign", 19349),
    ("structure_block", 19357),
    ("jigsaw", 19370),
    ("composter", 19372),
    ("target", 19381),
    ("bee_nest", 19397),
    ("beehive", 19421),
    ("honey_block", 19445),
    ("honeycomb_block", 19446),
    ("netherite_block", 19447),
    ("ancient_debris", 19448),
    ("crying_obsidian", 19449),
    ("respawn_anchor", 19450),
    ("potted_crimson_fungus", 19455),
    ("potted_warped_fungus", 19456),
    ("potted_crimson_roots", 19457),
    ("potted_warped_roots", 19458),
    ("lodestone", 19459),
    ("blackstone", 19460),
    ("blackstone_stairs", 19472),
    ("blackstone_wall", 19544),
    ("blackstone_slab", 19868),
    ("polished_blackstone", 19871),
    ("polished_blackstone_bricks", 19872),
    ("cracked_polished_blackstone_bricks", 19873),
    ("chiseled_polished_blackstone", 19874),
    ("polished_blackstone_brick_slab", 19878),
    ("polished_blackstone_brick_stairs", 19892),
    ("polished_blackstone_brick_wall", 19964),
    ("gilded_blackstone", 20285),
    ("polished_blackstone_stairs", 20297),
    ("polished_blackstone_slab", 20369),
    ("polished_blackstone_pressure_plate", 20373),
    ("polished_blackstone_button", 20383),
    ("polished_blackstone_wall", 20401),
    ("chiseled_nether_bricks", 20722),
    ("cracked_nether_bricks", 20723),
    ("quartz_bricks", 20724),
    ("candle", 20728),
    ("white_candle", 20744),
    ("orange_candle", 20760),
    ("magenta_candle", 20776),
    ("light_blue_candle", 20792),
    ("yellow_candle", 20808),
    ("lime_candle", 20824),
    ("pink_candle", 20840),
    ("gray_candle", 20856),
    ("light_gray_candle", 20872),
    ("cyan_candle", 20888),
    ("purple_candle", 20904),
    ("blue_candle", 20920),
    ("brown_candle", 20936),
    ("green_candle", 20952),
    ("red_candle", 20968),
    ("black_candle", 20984),
    ("candle_cake", 20998),
    ("white_candle_cake", 21000),
    ("orange_candle_cake", 21002),
    ("magenta_candle_cake", 21004),
    ("light_blue_candle_cake", 21006),
    ("yellow_candle_cake", 21008),
    ("lime_candle_cake", 21010),
    ("pink_candle_cake", 21012),
    ("gray_candle_cake", 21014),
    ("light_gray_candle_cake", 21016),
    ("cyan_candle_cake", 21018),
    ("purple_candle_cake", 21020),
    ("blue_candle_cake", 21022),
    ("brown_candle_cake", 21024),
    ("green_candle_cake", 21026),
    ("red_candle_cake", 21028),
    ("black_candle_cake", 21030),
    ("amethyst_block", 21031),
    ("budding_amethyst", 21032),
    ("amethyst_cluster", 21042),
    ("large_amethyst_bud", 21054),
    ("medium_amethyst_bud", 21066),
    ("small_amethyst_bud", 21078),
    ("tuff", 21081),
    ("tuff_slab", 21085),
    ("tuff_stairs", 21099),
    ("tuff_wall", 21171),
    ("polished_tuff", 21492),
    ("polished_tuff_slab", 21496),
    ("polished_tuff_stairs", 21510),
    ("polished_tuff_wall", 21582),
    ("chiseled_tuff", 21903),
    ("tuff_bricks", 21904),
    ("tuff_brick_slab", 21908),
    ("tuff_brick_stairs", 21922),
    ("tuff_brick_wall", 21994),
    ("chiseled_tuff_bricks", 22315),
    ("calcite", 22316),
    ("tinted_glass", 22317),
    ("powder_snow", 22318),
    ("sculk_sensor", 22320),
    ("calibrated_sculk_sensor", 22416),
    ("sculk", 22799),
    ("sculk_vein", 22927),
    ("sculk_catalyst", 22929),
    ("sculk_shrieker", 22937),
    ("copper_block", 22938),
    ("exposed_copper", 22939),
    ("weathered_copper", 22940),
    ("oxidized_copper", 22941),
    ("copper_ore", 22942),
    ("deepslate_copper_ore", 22943),
    ("oxidized_cut_copper", 22944),
    ("weathered_cut_copper", 22945),
    ("exposed_cut_copper", 22946),
    ("cut_copper", 22947),
    ("oxidized_chiseled_copper", 22948),
    ("weathered_chiseled_copper", 22949),
    ("exposed_chiseled_copper", 22950),
    ("chiseled_copper", 22951),
    ("waxed_oxidized_chiseled_copper", 22952),
    ("waxed_weathered_chiseled_copper", 22953),
    ("waxed_exposed_chiseled_copper", 22954),
    ("waxed_chiseled_copper", 22955),
    ("oxidized_cut_copper_stairs", 22967),
    ("weathered_cut_copper_stairs", 23047),
    ("exposed_cut_copper_stairs", 23127),
    ("cut_copper_stairs", 23207),
    ("oxidized_cut_copper_slab", 23279),
    ("weathered_cut_copper_slab", 23285),
    ("exposed_cut_copper_slab", 23291),
    ("cut_copper_slab", 23297),
    ("waxed_copper_block", 23300),
    ("waxed_weathered_copper", 23301),
    ("waxed_exposed_copper", 23302),
    ("waxed_oxidized_copper", 23303),
    ("waxed_oxidized_cut_copper", 23304),
    ("waxed_weathered_cut_copper", 23305),
    ("waxed_exposed_cut_copper", 23306),
    ("waxed_cut_copper", 23307),
    ("waxed_oxidized_cut_copper_stairs", 23319),
    ("waxed_weathered_cut_copper_stairs", 23399),
    ("waxed_exposed_cut_copper_stairs", 23479),
    ("waxed_cut_copper_stairs", 23559),
    ("waxed_oxidized_cut_copper_slab", 23631),
    ("waxed_weathered_cut_copper_slab", 23637),
    ("waxed_exposed_cut_copper_slab", 23643),
    ("waxed_cut_copper_slab", 23649),
    ("copper_door", 23663),
    ("exposed_copper_door", 23727),
    ("oxidized_copper_door", 23791),
    ("weathered_copper_door", 23855),
    ("waxed_copper_door", 23919),
    ("waxed_exposed_copper_door", 23983),
    ("waxed_oxidized_copper_door", 24047),
    ("waxed_weathered_copper_door", 24111),
    ("copper_trapdoor", 24179),
    ("exposed_copper_trapdoor", 24243),
    ("oxidized_copper_trapdoor", 24307),
    ("weathered_copper_trapdoor", 24371),
    ("waxed_copper_trapdoor", 24435),
    ("waxed_exposed_copper_trapdoor", 24499),
    ("waxed_oxidized_copper_trapdoor", 24563),
    ("waxed_weathered_copper_trapdoor", 24627),
    ("copper_grate", 24677),
    ("exposed_copper_grate", 24679),
    ("weathered_copper_grate", 24681),
    ("oxidized_copper_grate", 24683),
    ("waxed_copper_grate", 24685),
    ("waxed_exposed_copper_grate", 24687),
    ("waxed_weathered_copper_grate", 24689),
    ("waxed_oxidized_copper_grate", 24691),
    ("copper_bulb", 24695),
    ("exposed_copper_bulb", 24699),
    ("weathered_copper_bulb", 24703),
    ("oxidized_copper_bulb", 24707),
    ("waxed_copper_bulb", 24711),
    ("waxed_exposed_copper_bulb", 24715),
    ("waxed_weathered_copper_bulb", 24719),
    ("waxed_oxidized_copper_bulb", 24723),
    ("lightning_rod", 24743),
    ("pointed_dripstone", 24753),
    ("dripstone_block", 24768),
    ("cave_vines", 24770),
    ("cave_vines_plant", 24822),
    ("spore_blossom", 24823),
    ("azalea", 24824),
    ("flowering_azalea", 24825),
    ("moss_carpet", 24826),
    ("pink_petals", 24827),
    ("moss_block", 24843),
    ("big_dripleaf", 24845),
    ("big_dripleaf_stem", 24877),
    ("small_dripleaf", 24887),
    ("hanging_roots", 24901),
    ("rooted_dirt", 24902),
    ("mud", 24903),
    ("deepslate", 24905),
    ("cobbled_deepslate", 24907),
    ("cobbled_deepslate_stairs", 24919),
    ("cobbled_deepslate_slab", 24991),
    ("cobbled_deepslate_wall", 24997),
    ("polished_deepslate", 25318),
    ("polished_deepslate_stairs", 25330),
    ("polished_deepslate_slab", 25402),
    ("polished_deepslate_wall", 25408),
    ("deepslate_tiles", 25729),
    ("deepslate_tile_stairs", 25741),
    ("deepslate_tile_slab", 25813),
    ("deepslate_tile_wall", 25819),
    ("deepslate_bricks", 26140),
    ("deepslate_brick_stairs", 26152),
    ("deepslate_brick_slab", 26224),
    ("deepslate_brick_wall", 26230),
    ("chiseled_deepslate", 26551),
    ("cracked_deepslate_bricks", 26552),
    ("cracked_deepslate_tiles", 26553),
    ("infested_deepslate", 26555),
    ("smooth_basalt", 26557),
    ("raw_iron_block", 26558),
    ("raw_copper_block", 26559),
    ("raw_gold_block", 26560),
    ("potted_azalea_bush", 26561),
    ("potted_flowering_azalea_bush", 26562),
    ("ochre_froglight", 26564),
    ("verdant_froglight", 26567),
    ("pearlescent_froglight", 26570),
    ("frogspawn", 26572),
    ("reinforced_deepslate", 26573),
    ("decorated_pot", 26583),
    ("crafter", 26635),
    ("trial_spawner", 26644),
    ("vault", 26654),
    ("heavy_core", 26683),
];

/// (item ID, default state of the block it places), sorted by item ID.
pub static ITEM_BLOCKS: &[(i32, u16)] = &[
    (0, 0), // air
    (1, 1), // stone
    (2, 2), // granite
    (3, 3), // polished_granite
    (4, 4), // diorite
    (5, 5), // polished_diorite
    (6, 6), // andesite
    (7, 7), // polished_andesite
    (8, 24905), // deepslate
    (9, 24907), // cobbled_deepslate
    (10, 25318), // polished_deepslate
    (11, 22316), // calcite
    (12, 21081), // tuff
    (13, 21085), // tuff_slab
    (14, 21099), // tuff_stairs
    (15, 21171), // tuff_wall
    (16, 21903), // chiseled_tuff
    (17, 21492), // polished_tuff
    (18, 21496), // polished_tuff_slab
    (19, 21510), // polished_tuff_stairs
    (20, 21582), // polished_tuff_wall
    (21, 21904), // tuff_bricks
    (22, 21908), // tuff_brick_slab
    (23, 21922), // tuff_brick_stairs
    (24, 21994), // tuff_brick_wall
    (25, 22315), // chiseled_tuff_bricks
    (26, 24768), // dripstone_block
    (27, 9), // grass_block
    (28, 10), // dirt
    (29, 11), // coarse_dirt
    (30, 13), // podzol
    (31, 24902), // rooted_dirt
    (32, 24903), // mud
    (33, 18608), // crimson_nylium
    (34, 18591), // warped_nylium
    (35, 14), // cobblestone
    (36, 15), // oak_planks
    (37, 16), // spruce_planks
    (38, 17), // birch_planks
    (39, 18), // jungle_planks
    (40, 19), // acacia_planks
    (41, 20), // cherry_planks
    (42, 21), // dark_oak_planks
    (43, 22), // mangrove_planks
    (44, 23), // bamboo_planks
    (45, 18666), // crimson_planks
    (46, 18667), // warped_planks
    (47, 24), // bamboo_mosaic
    (48, 25), // oak_sapling
    (49, 27), // spruce_sapling
    (50, 29), // birch_sapling
    (51, 31), // jungle_sapling
    (52, 33), // acacia_sapling
    (53, 35), // cherry_sapling
    (54, 37), // dark_oak_sapling
    (55, 44), // mangrove_propagule
    (56, 79), // bedrock
    (57, 112), // sand
    (58, 113), // suspicious_sand
    (59, 119), // suspicious_gravel
    (60, 117), // red_sand
    (61, 118), // gravel
    (62, 127), // coal_ore
    (63, 128), // deepslate_coal_ore
    (64, 125), // iron_ore
    (65, 126), // deepslate_iron_ore
    (66, 22942), // copper_ore
    (67, 22943), // deepslate_copper_ore
    (68, 123), // gold_ore
    (69, 124), // deepslate_gold_ore
    (70, 5735), // redstone_ore
    (71, 5737), // deepslate_redstone_ore
    (72, 7511), // emerald_ore
    (73, 7512), // deepslate_emerald_ore
    (74, 520), // lapis_ore
    (75, 521), // deepslate_lapis_ore
    (76, 4274), // diamond_ore
    (77, 4275), // deepslate_diamond_ore
    (78, 129), // nether_gold_ore
    (79, 9224), // nether_quartz_ore
    (80, 19448), // ancient_debris
    (81, 10745), // coal_block
    (82, 26558), // raw_iron_block
    (83, 26559), // raw_copper_block
    (84, 26560), // raw_gold_block
    (85, 26683), // heavy_core
    (86, 21031), // amethyst_block
    (87, 21032), // budding_amethyst
    (88, 2092), // iron_block
    (89, 22938), // copper_block
    (90, 2091), // gold_block
    (91, 4276), // diamond_block
    (92, 19447), // netherite_block
    (93, 22939), // exposed_copper
    (94, 22940), // weathered_copper
    (95, 22941), // oxidized_copper
    (96, 22951), // chiseled_copper
    (97, 22950), // exposed_chiseled_copper
    (98, 22949), // weathered_chiseled_copper
    (99, 22948), // oxidized_chiseled_copper
    (100, 22947), // cut_copper
    (101, 22946), // exposed_cut_copper
    (102, 22945), // weathered_cut_copper
    (103, 22944), // oxidized_cut_copper
    (104, 23207), // cut_copper_stairs
    (105, 23127), // exposed_cut_copper_stairs
    (106, 23047), // weathered_cut_copper_stairs
    (107, 22967), // oxidized_cut_copper_stairs
    (108, 23297), // cut_copper_slab
    (109, 23291), // exposed_cut_copper_slab
    (110, 23285), // weathered_cut_copper_slab
    (111, 23279), // oxidized_cut_copper_slab
    (112, 23300), // waxed_copper_block
    (113, 23302), // waxed_exposed_copper
    (114, 23301), // waxed_weathered_copper
    (115, 23303), // waxed_oxidized_copper
    (116, 22955), // waxed_chiseled_copper
    (117, 22954), // waxed_exposed_chiseled_copper
    (118, 22953), // waxed_weathered_chiseled_copper
    (119, 22952), // waxed_oxidized_chiseled_copper
    (120, 23307), // waxed_cut_copper
    (121, 23306), // waxed_exposed_cut_copper
    (122, 23305), // waxed_weathered_cut_copper
    (123, 23304), // waxed_oxidized_cut_copper
    (124, 23559), // waxed_cut_copper_stairs
    (125, 23479), // waxed_exposed_cut_copper_stairs
    (126, 23399), // waxed_weathered_cut_copper_stairs
    (127, 23319), // waxed_oxidized_cut_copper_stairs
    (128, 23649), // waxed_cut_copper_slab
    (129, 23643), // waxed_exposed_cut_copper_slab
    (130, 23637), // waxed_weathered_cut_copper_slab
    (131, 23631), // waxed_oxidized_cut_copper_slab
    (132, 131), // oak_log
    (133, 134), // spruce_log
    (134, 137), // birch_log
    (135, 140), // jungle_log
    (136, 143), // acacia_log
    (137, 146), // cherry_log
    (138, 149), // dark_oak_log
    (139, 152), // mangrove_log
    (140, 155), // mangrove_roots
    (141, 157), // muddy_mangrove_roots
    (142, 18597), // crimson_stem
    (143, 18580), // warped_stem
    (144, 160), // bamboo_block
    (145, 181), // stripped_oak_log
    (146, 163), // stripped_spruce_log
    (147, 166), // stripped_birch_log
    (148, 169), // stripped_jungle_log
    (149, 172), // stripped_acacia_log
    (150, 175), // stripped_cherry_log
    (151, 178), // stripped_dark_oak_log
    (152, 184), // stripped_mangrove_log
    (153, 18600), // stripped_crimson_stem
    (154, 18583), // stripped_warped_stem
    (155, 214), // stripped_oak_wood
    (156, 217), // stripped_spruce_wood
    (157, 220), // stripped_birch_wood
    (158, 223), // stripped_jungle_wood
    (159, 226), // stripped_acacia_wood
    (160, 229), // stripped_cherry_wood
    (161, 232), // stripped_dark_oak_wood
    (162, 235), // stripped_mangrove_wood
    (163, 18606), // stripped_crimson_hyphae
    (164, 18589), // stripped_warped_hyphae
    (165, 187), // stripped_bamboo_block
    (166, 190), // oak_wood
    (167, 193), // spruce_wood
    (168, 196), // birch_wood
    (169, 199), // jungle_wood
    (170, 202), // acacia_wood
    (171, 205), // cherry_wood
    (172, 208), // dark_oak_wood
    (173, 211), // mangrove_wood
    (174, 18603), // crimson_hyphae
    (175, 18586), // warped_hyphae
    (176, 264), // oak_leaves
    (177, 292), // spruce_leaves
    (178, 320), // birch_leaves
    (179, 348), // jungle_leaves
    (180, 376), // acacia_leaves
    (181, 404), // cherry_leaves
    (182, 432), // dark_oak_leaves
    (183, 460), // mangrove_leaves
    (184, 488), // azalea_leaves
    (185, 516), // flowering_azalea_leaves
    (186, 517), // sponge
    (187, 518), // wet_sponge
    (188, 519), // glass
    (189, 22317), // tinted_glass
    (190, 522), // lapis_block
    (191, 535), // sandstone
    (192, 536), // chiseled_sandstone
    (193, 537), // cut_sandstone
    (194, 2004), // cobweb
    (195, 2005), // short_grass
    (196, 2006), // fern
    (197, 24824), // azalea
    (198, 24825), // flowering_azalea
    (199, 2007), // dead_bush
    (200, 2008), // seagrass
    (201, 12933), // sea_pickle
    (202, 2047), // white_wool
    (203, 2048), // orange_wool
    (204, 2049), // magenta_wool
    (205, 2050), // light_blue_wool
    (206, 2051), // yellow_wool
    (207, 2052), // lime_wool
    (208, 2053), // pink_wool
    (209, 2054), // gray_wool
    (210, 2055), // light_gray_wool
    (211, 2056), // cyan_wool
    (212, 2057), // purple_wool
    (213, 2058), // blue_wool
    (214, 2059), // brown_wool
    (215, 2060), // green_wool
    (216, 2061), // red_wool
    (217, 2062), // black_wool
    (218, 2075), // dandelion
    (219, 2077), // poppy
    (220, 2078), // blue_orchid
    (221, 2079), // allium
    (222, 2080), // azure_bluet
    (223, 2081), // red_tulip
    (224, 2082), // orange_tulip
    (225, 2083), // white_tulip
    (226, 2084), // pink_tulip
    (227, 2085), // oxeye_daisy
    (228, 2086), // cornflower
    (229, 2088), // lily_of_the_valley
    (230, 2087), // wither_rose
    (231, 2076), // torchflower
    (232, 12508), // pitcher_plant
    (233, 24823), // spore_blossom
    (234, 2089), // brown_mushroom
    (235, 2090), // red_mushroom
    (236, 18609), // crimson_fungus
    (237, 18592), // warped_fungus
    (238, 18665), // crimson_roots
    (239, 18594), // warped_roots
    (240, 18595), // nether_sprouts
    (241, 18611), // weeping_vines
    (242, 18638), // twisting_vines
    (243, 5799), // sugar_cane
    (244, 12760), // kelp
    (245, 24826), // moss_carpet
    (246, 24827), // pink_petals
    (247, 24843), // moss_block
    (248, 24901), // hanging_roots
    (249, 24845), // big_dripleaf
    (250, 24887), // small_dripleaf
    (251, 12945), // bamboo
    (252, 11165), // oak_slab
    (253, 11171), // spruce_slab
    (254, 11177), // birch_slab
    (255, 11183), // jungle_slab
    (256, 11189), // acacia_slab
    (257, 11195), // cherry_slab
    (258, 11201), // dark_oak_slab
    (259, 11207), // mangrove_slab
    (260, 11213), // bamboo_slab
    (261, 11219), // bamboo_mosaic_slab
    (262, 18671), // crimson_slab
    (263, 18677), // warped_slab
    (264, 11225), // stone_slab
    (265, 11231), // smooth_stone_slab
    (266, 11237), // sandstone_slab
    (267, 11243), // cut_sandstone_slab
    (268, 11249), // petrified_oak_slab
    (269, 11255), // cobblestone_slab
    (270, 11261), // brick_slab
    (271, 11267), // stone_brick_slab
    (272, 11273), // mud_brick_slab
    (273, 11279), // nether_brick_slab
    (274, 11285), // quartz_slab
    (275, 11291), // red_sandstone_slab
    (276, 11297), // cut_red_sandstone_slab
    (277, 11303), // purpur_slab
    (278, 10709), // prismarine_slab
    (279, 10715), // prismarine_brick_slab
    (280, 10721), // dark_prismarine_slab
    (281, 11308), // smooth_quartz
    (282, 11309), // smooth_red_sandstone
    (283, 11307), // smooth_sandstone
    (284, 11306), // smooth_stone
    (285, 2093), // bricks
    (286, 2096), // bookshelf
    (287, 2160), // chiseled_bookshelf
    (288, 26583), // decorated_pot
    (289, 2353), // mossy_cobblestone
    (290, 2354), // obsidian
    (291, 2355), // torch
    (292, 12338), // end_rod
    (293, 12403), // chorus_plant
    (294, 12404), // chorus_flower
    (295, 12410), // purpur_block
    (296, 12412), // purpur_pillar
    (297, 12425), // purpur_stairs
    (298, 2873), // spawner
    (299, 2955), // chest
    (300, 4277), // crafting_table
    (301, 4286), // farmland
    (302, 4295), // furnace
    (303, 4655), // ladder
    (304, 4693), // cobblestone_stairs
    (305, 5772), // snow
    (306, 5780), // ice
    (307, 5781), // snow_block
    (308, 5782), // cactus
    (309, 5798), // clay
    (310, 5816), // jukebox
    (311, 5848), // oak_fence
    (312, 11597), // spruce_fence
    (313, 11629), // birch_fence
    (314, 11661), // jungle_fence
    (315, 11693), // acacia_fence
    (316, 11725), // cherry_fence
    (317, 11757), // dark_oak_fence
    (318, 11789), // mangrove_fence
    (319, 11821), // bamboo_fence
    (320, 18715), // crimson_fence
    (321, 18747), // warped_fence
    (322, 6811), // pumpkin
    (323, 5866), // carved_pumpkin
    (324, 5870), // jack_o_lantern
    (325, 5849), // netherrack
    (326, 5850), // soul_sand
    (327, 5851), // soul_soil
    (328, 5853), // basalt
    (329, 5856), // polished_basalt
    (330, 26557), // smooth_basalt
    (331, 5858), // soul_torch
    (332, 5863), // glowstone
    (333, 6543), // infested_stone
    (334, 6544), // infested_cobblestone
    (335, 6545), // infested_stone_bricks
    (336, 6546), // infested_mossy_stone_bricks
    (337, 6547), // infested_cracked_stone_bricks
    (338, 6548), // infested_chiseled_stone_bricks
    (339, 26555), // infested_deepslate
    (340, 6537), // stone_bricks
    (341, 6538), // mossy_stone_bricks
    (342, 6539), // cracked_stone_bricks
    (343, 6540), // chiseled_stone_bricks
    (344, 6541), // packed_mud
    (345, 6542), // mud_bricks
    (346, 26140), // deepslate_bricks
    (347, 26552), // cracked_deepslate_bricks
    (348, 25729), // deepslate_tiles
    (349, 26553), // cracked_deepslate_tiles
    (350, 26551), // chiseled_deepslate
    (351, 26573), // reinforced_deepslate
    (352, 6549), // brown_mushroom_block
    (353, 6613), // red_mushroom_block
    (354, 6677), // mushroom_stem
    (355, 6772), // iron_bars
    (356, 6776), // chain
    (357, 6810), // glass_pane
    (358, 6812), // melon
    (359, 6868), // vine
    (360, 6996), // glow_lichen
    (361, 7040), // brick_stairs
    (362, 7120), // stone_brick_stairs
    (363, 7200), // mud_brick_stairs
    (364, 7270), // mycelium
    (365, 7271), // lily_pad
    (366, 7272), // nether_bricks
    (367, 20723), // cracked_nether_bricks
    (368, 20722), // chiseled_nether_bricks
    (369, 7304), // nether_brick_fence
    (370, 7316), // nether_brick_stairs
    (371, 22799), // sculk
    (372, 22927), // sculk_vein
    (373, 22929), // sculk_catalyst
    (374, 22937), // sculk_shrieker
    (375, 7389), // enchanting_table
    (376, 7411), // end_portal_frame
    (377, 7415), // end_stone
    (378, 12494), // end_stone_bricks
    (379, 7416), // dragon_egg
    (380, 7442), // sandstone_stairs
    (381, 7514), // ender_chest
    (382, 7665), // emerald_block
    (383, 2885), // oak_stairs
    (384, 7677), // spruce_stairs
    (385, 7757), // birch_stairs
    (386, 7837), // jungle_stairs
    (387, 9895), // acacia_stairs
    (388, 9975), // cherry_stairs
    (389, 10055), // dark_oak_stairs
    (390, 10135), // mangrove_stairs
    (391, 10215), // bamboo_stairs
    (392, 10295), // bamboo_mosaic_stairs
    (393, 18951), // crimson_stairs
    (394, 19031), // warped_stairs
    (395, 7912), // command_block
    (396, 7918), // beacon
    (397, 7922), // cobblestone_wall
    (398, 8246), // mossy_cobblestone_wall
    (399, 14163), // brick_wall
    (400, 14487), // prismarine_wall
    (401, 14811), // red_sandstone_wall
    (402, 15135), // mossy_stone_brick_wall
    (403, 15459), // granite_wall
    (404, 15783), // stone_brick_wall
    (405, 16107), // mud_brick_wall
    (406, 16431), // nether_brick_wall
    (407, 16755), // andesite_wall
    (408, 17079), // red_nether_brick_wall
    (409, 17403), // sandstone_wall
    (410, 17727), // end_stone_brick_wall
    (411, 18051), // diorite_wall
    (412, 19544), // blackstone_wall
    (413, 20401), // polished_blackstone_wall
    (414, 19964), // polished_blackstone_brick_wall
    (415, 24997), // cobbled_deepslate_wall
    (416, 25408), // polished_deepslate_wall
    (417, 26230), // deepslate_brick_wall
    (418, 25819), // deepslate_tile_wall
    (419, 9107), // anvil
    (420, 9111), // chipped_anvil
    (421, 9115), // damaged_anvil
    (422, 9236), // chiseled_quartz_block
    (423, 9235), // quartz_block
    (424, 20724), // quartz_bricks
    (425, 9238), // quartz_pillar
    (426, 9251), // quartz_stairs
    (427, 9356), // white_terracotta
    (428, 9357), // orange_terracotta
    (429, 9358), // magenta_terracotta
    (430, 9359), // light_blue_terracotta
    (431, 9360), // yellow_terracotta
    (432, 9361), // lime_terracotta
    (433, 9362), // pink_terracotta
    (434, 9363), // gray_terracotta
    (435, 9364), // light_gray_terracotta
    (436, 9365), // cyan_terracotta
    (437, 9366), // purple_terracotta
    (438, 9367), // blue_terracotta
    (439, 9368), // brown_terracotta
    (440, 9369), // green_terracotta
    (441, 9370), // red_terracotta
    (442, 9371), // black_terracotta
    (443, 10366), // barrier
    (444, 10398), // light
    (445, 10726), // hay_block
    (446, 10728), // white_carpet
    (447, 10729), // orange_carpet
    (448, 10730), // magenta_carpet
    (449, 10731), // light_blue_carpet
    (450, 10732), // yellow_carpet
    (451, 10733), // lime_carpet
    (452, 10734), // pink_carpet
    (453, 10735), // gray_carpet
    (454, 10736), // light_gray_carpet
    (455, 10737), // cyan_carpet
    (456, 10738), // purple_carpet
    (457, 10739), // blue_carpet
    (458, 10740), // brown_carpet
    (459, 10741), // green_carpet
    (460, 10742), // red_carpet
    (461, 10743), // black_carpet
    (462, 10744), // terracotta
    (463, 10746), // packed_ice
    (464, 12513), // dirt_path
    (465, 10748), // sunflower
    (466, 10750), // lilac
    (467, 10752), // rose_bush
    (468, 10754), // peony
    (469, 10756), // tall_grass
    (470, 10758), // large_fern
    (471, 5945), // white_stained_glass
    (472, 5946), // orange_stained_glass
    (473, 5947), // magenta_stained_glass
    (474, 5948), // light_blue_stained_glass
    (475, 5949), // yellow_stained_glass
    (476, 5950), // lime_stained_glass
    (477, 5951), // pink_stained_glass
    (478, 5952), // gray_stained_glass
    (479, 5953), // light_gray_stained_glass
    (480, 5954), // cyan_stained_glass
    (481, 5955), // purple_stained_glass
    (482, 5956), // blue_stained_glass
    (483, 5957), // brown_stained_glass
    (484, 5958), // green_stained_glass
    (485, 5959), // red_stained_glass
    (486, 5960), // black_stained_glass
    (487, 9403), // white_stained_glass_pane
    (488, 9435), // orange_stained_glass_pane
    (489, 9467), // magenta_stained_glass_pane
    (490, 9499), // light_blue_stained_glass_pane
    (491, 9531), // yellow_stained_glass_pane
    (492, 9563), // lime_stained_glass_pane
    (493, 9595), // pink_stained_glass_pane
    (494, 9627), // gray_stained_glass_pane
    (495, 9659), // light_gray_stained_glass_pane
    (496, 9691), // cyan_stained_glass_pane
    (497, 9723), // purple_stained_glass_pane
    (498, 9755), // blue_stained_glass_pane
    (499, 9787), // brown_stained_glass_pane
    (500, 9819), // green_stained_glass_pane
    (501, 9851), // red_stained_glass_pane
    (502, 9883), // black_stained_glass_pane
    (503, 10463), // prismarine
    (504, 10464), // prismarine_bricks
    (505, 10465), // dark_prismarine
    (506, 10477), // prismarine_stairs
    (507, 10557), // prismarine_brick_stairs
    (508, 10637), // dark_prismarine_stairs
    (509, 10724), // sea_lantern
    (510, 11079), // red_sandstone
    (511, 11080), // chiseled_red_sandstone
    (512, 11081), // cut_red_sandstone
    (513, 11093), // red_sandstone_stairs
    (514, 12521), // repeating_command_block
    (515, 12533), // chain_command_block
    (516, 12543), // magma_block
    (517, 12544), // nether_wart_block
    (518, 18593), // warped_wart_block
    (519, 12545), // red_nether_bricks
    (520, 12547), // bone_block
    (521, 12549), // structure_void
    (522, 12566), // shulker_box
    (523, 12572), // white_shulker_box
    (524, 12578), // orange_shulker_box
    (525, 12584), // magenta_shulker_box
    (526, 12590), // light_blue_shulker_box
    (527, 12596), // yellow_shulker_box
    (528, 12602), // lime_shulker_box
    (529, 12608), // pink_shulker_box
    (530, 12614), // gray_shulker_box
    (531, 12620), // light_gray_shulker_box
    (532, 12626), // cyan_shulker_box
    (533, 12632), // purple_shulker_box
    (534, 12638), // blue_shulker_box
    (535, 12644), // brown_shulker_box
    (536, 12650), // green_shulker_box
    (537, 12656), // red_shulker_box
    (538, 12662), // black_shulker_box
    (539, 12664), // white_glazed_terracotta
    (540, 12668), // orange_glazed_terracotta
    (541, 12672), // magenta_glazed_terracotta
    (542, 12676), // light_blue_glazed_terracotta
    (543, 12680), // yellow_glazed_terracotta
    (544, 12684), // lime_glazed_terracotta
    (545, 12688), // pink_glazed_terracotta
    (546, 12692), // gray_glazed_terracotta
    (547, 12696), // light_gray_glazed_terracotta
    (548, 12700), // cyan_glazed_terracotta
    (549, 12704), // purple_glazed_terracotta
    (550, 12708), // blue_glazed_terracotta
    (551, 12712), // brown_glazed_terracotta
    (552, 12716), // green_glazed_terracotta
    (553, 12720), // red_glazed_terracotta
    (554, 12724), // black_glazed_terracotta
    (555, 12728), // white_concrete
    (556, 12729), // orange_concrete
    (557, 12730), // magenta_concrete
    (558, 12731), // light_blue_concrete
    (559, 12732), // yellow_concrete
    (560, 12733), // lime_concrete
    (561, 12734), // pink_concrete
    (562, 12735), // gray_concrete
    (563, 12736), // light_gray_concrete
    (564, 12737), // cyan_concrete
    (565, 12738), // purple_concrete
    (566, 12739), // blue_concrete
    (567, 12740), // brown_concrete
    (568, 12741), // green_concrete
    (569, 12742), // red_concrete
    (570, 12743), // black_concrete
    (571, 12744), // white_concrete_powder
    (572, 12745), // orange_concrete_powder
    (573, 12746), // magenta_concrete_powder
    (574, 12747), // light_blue_concrete_powder
    (575, 12748), // yellow_concrete_powder
    (576, 12749), // lime_concrete_powder
    (577, 12750), // pink_concrete_powder
    (578, 12751), // gray_concrete_powder
    (579, 12752), // light_gray_concrete_powder
    (580, 12753), // cyan_concrete_powder
    (581, 12754), // purple_concrete_powder
    (582, 12755), // blue_concrete_powder
    (583, 12756), // brown_concrete_powder
    (584, 12757), // green_concrete_powder
    (585, 12758), // red_concrete_powder
    (586, 12759), // black_concrete_powder
    (587, 12788), // turtle_egg
    (588, 12800), // sniffer_egg
    (589, 12803), // dead_tube_coral_block
    (590, 12804), // dead_brain_coral_block
    (591, 12805), // dead_bubble_coral_block
    (592, 12806), // dead_fire_coral_block
    (593, 12807), // dead_horn_coral_block
    (594, 12808), // tube_coral_block
    (595, 12809), // brain_coral_block
    (596, 12810), // bubble_coral_block
    (597, 12811), // fire_coral_block
    (598, 12812), // horn_coral_block
    (599, 12823), // tube_coral
    (600, 12825), // brain_coral
    (601, 12827), // bubble_coral
    (602, 12829), // fire_coral
    (603, 12831), // horn_coral
    (604, 12815), // dead_brain_coral
    (605, 12817), // dead_bubble_coral
    (606, 12819), // dead_fire_coral
    (607, 12821), // dead_horn_coral
    (608, 12813), // dead_tube_coral
    (609, 12843), // tube_coral_fan
    (610, 12845), // brain_coral_fan
    (611, 12847), // bubble_coral_fan
    (612, 12849), // fire_coral_fan
    (613, 12851), // horn_coral_fan
    (614, 12833), // dead_tube_coral_fan
    (615, 12835), // dead_brain_coral_fan
    (616, 12837), // dead_bubble_coral_fan
    (617, 12839), // dead_fire_coral_fan
    (618, 12841), // dead_horn_coral_fan
    (619, 12941), // blue_ice
    (620, 12942), // conduit
    (621, 12973), // polished_granite_stairs
    (622, 13053), // smooth_red_sandstone_stairs
    (623, 13133), // mossy_stone_brick_stairs
    (624, 13213), // polished_diorite_stairs
    (625, 13293), // mossy_cobblestone_stairs
    (626, 13373), // end_stone_brick_stairs
    (627, 13453), // stone_stairs
    (628, 13533), // smooth_sandstone_stairs
    (629, 13613), // smooth_quartz_stairs
    (630, 13693), // granite_stairs
    (631, 13773), // andesite_stairs
    (632, 13853), // red_nether_brick_stairs
    (633, 13933), // polished_andesite_stairs
    (634, 14013), // diorite_stairs
    (635, 24919), // cobbled_deepslate_stairs
    (636, 25330), // polished_deepslate_stairs
    (637, 26152), // deepslate_brick_stairs
    (638, 25741), // deepslate_tile_stairs
    (639, 14085), // polished_granite_slab
    (640, 14091), // smooth_red_sandstone_slab
    (641, 14097), // mossy_stone_brick_slab
    (642, 14103), // polished_diorite_slab
    (643, 14109), // mossy_cobblestone_slab
    (644, 14115), // end_stone_brick_slab
    (645, 14121), // smooth_sandstone_slab
    (646, 14127), // smooth_quartz_slab
    (647, 14133), // granite_slab
    (648, 14139), // andesite_slab
    (649, 14145), // red_nether_brick_slab
    (650, 14151), // polished_andesite_slab
    (651, 14157), // diorite_slab
    (652, 24991), // cobbled_deepslate_slab
    (653, 25402), // polished_deepslate_slab
    (654, 26224), // deepslate_brick_slab
    (655, 25813), // deepslate_tile_slab
    (656, 18403), // scaffolding
    (658, 5738), // redstone_torch
    (659, 9223), // redstone_block
    (660, 5884), // repeater
    (661, 9176), // comparator
    (662, 2017), // piston
    (663, 1998), // sticky_piston
    (664, 10364), // slime_block
    (665, 19445), // honey_block
    (666, 12555), // observer
    (667, 9225), // hopper
    (668, 524), // dispenser
    (669, 9345), // dropper
    (670, 18453), // lectern
    (671, 19381), // target
    (672, 5635), // lever
    (673, 24743), // lightning_rod
    (674, 9207), // daylight_detector
    (675, 22320), // sculk_sensor
    (676, 22416), // calibrated_sculk_sensor
    (677, 7530), // tripwire_hook
    (678, 9120), // trapped_chest
    (679, 2095), // tnt
    (680, 7418), // redstone_lamp
    (681, 539), // note_block
    (682, 5757), // stone_button
    (683, 20383), // polished_blackstone_button
    (684, 8620), // oak_button
    (685, 8644), // spruce_button
    (686, 8668), // birch_button
    (687, 8692), // jungle_button
    (688, 8716), // acacia_button
    (689, 8740), // cherry_button
    (690, 8764), // dark_oak_button
    (691, 8788), // mangrove_button
    (692, 8812), // bamboo_button
    (693, 19109), // crimson_button
    (694, 19133), // warped_button
    (695, 5651), // stone_pressure_plate
    (696, 20373), // polished_blackstone_pressure_plate
    (697, 9143), // light_weighted_pressure_plate
    (698, 9159), // heavy_weighted_pressure_plate
    (699, 5717), // oak_pressure_plate
    (700, 5719), // spruce_pressure_plate
    (701, 5721), // birch_pressure_plate
    (702, 5723), // jungle_pressure_plate
    (703, 5725), // acacia_pressure_plate
    (704, 5727), // cherry_pressure_plate
    (705, 5729), // dark_oak_pressure_plate
    (706, 5731), // mangrove_pressure_plate
    (707, 5733), // bamboo_pressure_plate
    (708, 18681), // crimson_pressure_plate
    (709, 18683), // warped_pressure_plate
    (710, 5663), // iron_door
    (711, 4601), // oak_door
    (712, 11833), // spruce_door
    (713, 11897), // birch_door
    (714, 11961), // jungle_door
    (715, 12025), // acacia_door
    (716, 12089), // cherry_door
    (717, 12153), // dark_oak_door
    (718, 12217), // mangrove_door
    (719, 12281), // bamboo_door
    (720, 19159), // crimson_door
    (721, 19223), // warped_door
    (722, 23663), // copper_door
    (723, 23727), // exposed_copper_door
    (724, 23855), // weathered_copper_door
    (725, 23791), // oxidized_copper_door
    (726, 23919), // waxed_copper_door
    (727, 23983), // waxed_exposed_copper_door
    (728, 24111), // waxed_weathered_copper_door
    (729, 24047), // waxed_oxidized_copper_door
    (730, 10414), // iron_trapdoor
    (731, 5976), // oak_trapdoor
    (732, 6040), // spruce_trapdoor
    (733, 6104), // birch_trapdoor
    (734, 6168), // jungle_trapdoor
    (735, 6232), // acacia_trapdoor
    (736, 6296), // cherry_trapdoor
    (737, 6360), // dark_oak_trapdoor
    (738, 6424), // mangrove_trapdoor
    (739, 6488), // bamboo_trapdoor
    (740, 18763), // crimson_trapdoor
    (741, 18827), // warped_trapdoor
    (742, 24179), // copper_trapdoor
    (743, 24243), // exposed_copper_trapdoor
    (744, 24371), // weathered_copper_trapdoor
    (745, 24307), // oxidized_copper_trapdoor
    (746, 24435), // waxed_copper_trapdoor
    (747, 24499), // waxed_exposed_copper_trapdoor
    (748, 24627), // waxed_weathered_copper_trapdoor
    (749, 24563), // waxed_oxidized_copper_trapdoor
    (750, 7004), // oak_fence_gate
    (751, 11317), // spruce_fence_gate
    (752, 11349), // birch_fence_gate
    (753, 11381), // jungle_fence_gate
    (754, 11413), // acacia_fence_gate
    (755, 11445), // cherry_fence_gate
    (756, 11477), // dark_oak_fence_gate
    (757, 11509), // mangrove_fence_gate
    (758, 11541), // bamboo_fence_gate
    (759, 18883), // crimson_fence_gate
    (760, 18915), // warped_fence_gate
    (761, 1957), // powered_rail
    (762, 1981), // detector_rail
    (763, 4663), // rail
    (764, 9333), // activator_rail
    (792, 19357), // structure_block
    (793, 19370), // jigsaw
    (854, 4278), // wheat
    (886, 4303), // oak_sign
    (887, 4335), // spruce_sign
    (888, 4367), // birch_sign
    (889, 4463), // jungle_sign
    (890, 4399), // acacia_sign
    (891, 4431), // cherry_sign
    (892, 4495), // dark_oak_sign
    (893, 4527), // mangrove_sign
    (894, 4559), // bamboo_sign
    (895, 19277), // crimson_sign
    (896, 19309), // warped_sign
    (897, 4867), // oak_hanging_sign
    (898, 4931), // spruce_hanging_sign
    (899, 4995), // birch_hanging_sign
    (900, 5187), // jungle_hanging_sign
    (901, 5059), // acacia_hanging_sign
    (902, 5123), // cherry_hanging_sign
    (903, 5251), // dark_oak_hanging_sign
    (904, 5443), // mangrove_hanging_sign
    (905, 5507), // bamboo_hanging_sign
    (906, 5315), // crimson_hanging_sign
    (907, 5379), // warped_hanging_sign
    (923, 12787), // dried_kelp_block
    (963, 5874), // cake
    (964, 1691), // white_bed
    (965, 1707), // orange_bed
    (966, 1723), // magenta_bed
    (967, 1739), // light_blue_bed
    (968, 1755), // yellow_bed
    (969, 1771), // lime_bed
    (970, 1787), // pink_bed
    (971, 1803), // gray_bed
    (972, 1819), // light_gray_bed
    (973, 1835), // cyan_bed
    (974, 1851), // purple_bed
    (975, 1867), // blue_bed
    (976, 1883), // brown_bed
    (977, 1899), // green_bed
    (978, 1915), // red_bed
    (979, 1931), // black_bed
    (981, 26635), // crafter
    (997, 7385), // nether_wart
    (1004, 7397), // brewing_stand
    (1005, 7398), // cauldron
    (1096, 8567), // flower_pot
    (1103, 8843), // skeleton_skull
    (1104, 8883), // wither_skeleton_skull
    (1105, 8963), // player_head
    (1106, 8923), // zombie_head
    (1107, 9003), // creeper_head
    (1108, 9043), // dragon_head
    (1109, 9083), // piglin_head
    (1133, 10759), // white_banner
    (1134, 10775), // orange_banner
    (1135, 10791), // magenta_banner
    (1136, 10807), // light_blue_banner
    (1137, 10823), // yellow_banner
    (1138, 10839), // lime_banner
    (1139, 10855), // pink_banner
    (1140, 10871), // gray_banner
    (1141, 10887), // light_gray_banner
    (1142, 10903), // cyan_banner
    (1143, 10919), // purple_banner
    (1144, 10935), // blue_banner
    (1145, 10951), // brown_banner
    (1146, 10967), // green_banner
    (1147, 10983), // red_banner
    (1148, 10999), // black_banner
    (1194, 18404), // loom
    (1204, 19372), // composter
    (1205, 18409), // barrel
    (1206, 18421), // smoker
    (1207, 18429), // blast_furnace
    (1208, 18436), // cartography_table
    (1209, 18437), // fletching_table
    (1210, 18442), // grindstone
    (1211, 18466), // smithing_table
    (1212, 18467), // stonecutter
    (1213, 18472), // bell
    (1214, 18506), // lantern
    (1215, 18510), // soul_lantern
    (1218, 18514), // campfire
    (1219, 18546), // soul_campfire
    (1220, 18610), // shroomlight
    (1222, 19397), // bee_nest
    (1223, 19421), // beehive
    (1225, 19446), // honeycomb_block
    (1226, 19459), // lodestone
    (1227, 19449), // crying_obsidian
    (1228, 19460), // blackstone
    (1229, 19868), // blackstone_slab
    (1230, 19472), // blackstone_stairs
    (1231, 20285), // gilded_blackstone
    (1232, 19871), // polished_blackstone
    (1233, 20369), // polished_blackstone_slab
    (1234, 20297), // polished_blackstone_stairs
    (1235, 19874), // chiseled_polished_blackstone
    (1236, 19872), // polished_blackstone_bricks
    (1237, 19878), // polished_blackstone_brick_slab
    (1238, 19892), // polished_blackstone_brick_stairs
    (1239, 19873), // cracked_polished_blackstone_bricks
    (1240, 19450), // respawn_anchor
    (1241, 20728), // candle
    (1242, 20744), // white_candle
    (1243, 20760), // orange_candle
    (1244, 20776), // magenta_candle
    (1245, 20792), // light_blue_candle
    (1246, 20808), // yellow_candle
    (1247, 20824), // lime_candle
    (1248, 20840), // pink_candle
    (1249, 20856), // gray_candle
    (1250, 20872), // light_gray_candle
    (1251, 20888), // cyan_candle
    (1252, 20904), // purple_candle
    (1253, 20920), // blue_candle
    (1254, 20936), // brown_candle
    (1255, 20952), // green_candle
    (1256, 20968), // red_candle
    (1257, 20984), // black_candle
    (1258, 21078), // small_amethyst_bud
    (1259, 21066), // medium_amethyst_bud
    (1260, 21054), // large_amethyst_bud
    (1261, 21042), // amethyst_cluster
    (1262, 24753), // pointed_dripstone
    (1263, 26564), // ochre_froglight
    (1264, 26567), // verdant_froglight
    (1265, 26570), // pearlescent_froglight
    (1266, 26572), // frogspawn
    (1311, 24677), // copper_grate
    (1312, 24679), // exposed_copper_grate
    (1313, 24681), // weathered_copper_grate
    (1314, 24683), // oxidized_copper_grate
    (1315, 24685), // waxed_copper_grate
    (1316, 24687), // waxed_exposed_copper_grate
    (1317, 24689), // waxed_weathered_copper_grate
    (1318, 24691), // waxed_oxidized_copper_grate
    (1319, 24695), // copper_bulb
    (1320, 24699), // exposed_copper_bulb
    (1321, 24703), // weathered_copper_bulb
    (1322, 24707), // oxidized_copper_bulb
    (1323, 24711), // waxed_copper_bulb
    (1324, 24715), // waxed_exposed_copper_bulb
    (1325, 24719), // waxed_weathered_copper_bulb
    (1326, 24723), // waxed_oxidized_copper_bulb
    (1327, 26644), // trial_spawner
    (1330, 26654), // vault
];

/// The state ID an item places, or `None` if it is not a block item.
pub fn block_for_item(item_id: i32) -> Option<u16> {
    ITEM_BLOCKS.binary_search_by_key(&item_id, |(i, _)| *i).ok().map(|i| ITEM_BLOCKS[i].1)
}

/// The default state ID for a block name such as "stone". Accepts the
/// name with or without the "minecraft:" prefix.
pub fn default_state(name: &str) -> Option<u16> {
    let name = name.strip_prefix("minecraft:").unwrap_or(name);
    BLOCK_STATES.iter().find(|(n, _)| *n == name).map(|(_, s)| *s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stone_item_places_stone() {
        assert_eq!(block_for_item(1), Some(1));
    }

    #[test]
    fn non_block_items_place_nothing() {
        // 1.21.1 item 1000-ish range includes non-block items; an id above the table is none.
        assert_eq!(block_for_item(i32::MAX), None);
    }
}

/// Block type IDs for the "mined" statistic, from the 1.21.1 blocks.json.
pub static BLOCK_IDS: &[(&str, i32)] = &[
    ("air", 0),
    ("stone", 1),
    ("granite", 2),
    ("polished_granite", 3),
    ("diorite", 4),
    ("polished_diorite", 5),
    ("andesite", 6),
    ("polished_andesite", 7),
    ("grass_block", 8),
    ("dirt", 9),
    ("coarse_dirt", 10),
    ("podzol", 11),
    ("cobblestone", 12),
    ("oak_planks", 13),
    ("spruce_planks", 14),
    ("birch_planks", 15),
    ("jungle_planks", 16),
    ("acacia_planks", 17),
    ("cherry_planks", 18),
    ("dark_oak_planks", 19),
    ("mangrove_planks", 20),
    ("bamboo_planks", 21),
    ("bamboo_mosaic", 22),
    ("oak_sapling", 23),
    ("spruce_sapling", 24),
    ("birch_sapling", 25),
    ("jungle_sapling", 26),
    ("acacia_sapling", 27),
    ("cherry_sapling", 28),
    ("dark_oak_sapling", 29),
    ("mangrove_propagule", 30),
    ("bedrock", 31),
    ("water", 32),
    ("lava", 33),
    ("sand", 34),
    ("suspicious_sand", 35),
    ("red_sand", 36),
    ("gravel", 37),
    ("suspicious_gravel", 38),
    ("gold_ore", 39),
    ("deepslate_gold_ore", 40),
    ("iron_ore", 41),
    ("deepslate_iron_ore", 42),
    ("coal_ore", 43),
    ("deepslate_coal_ore", 44),
    ("nether_gold_ore", 45),
    ("oak_log", 46),
    ("spruce_log", 47),
    ("birch_log", 48),
    ("jungle_log", 49),
    ("acacia_log", 50),
    ("cherry_log", 51),
    ("dark_oak_log", 52),
    ("mangrove_log", 53),
    ("mangrove_roots", 54),
    ("muddy_mangrove_roots", 55),
    ("bamboo_block", 56),
    ("stripped_spruce_log", 57),
    ("stripped_birch_log", 58),
    ("stripped_jungle_log", 59),
    ("stripped_acacia_log", 60),
    ("stripped_cherry_log", 61),
    ("stripped_dark_oak_log", 62),
    ("stripped_oak_log", 63),
    ("stripped_mangrove_log", 64),
    ("stripped_bamboo_block", 65),
    ("oak_wood", 66),
    ("spruce_wood", 67),
    ("birch_wood", 68),
    ("jungle_wood", 69),
    ("acacia_wood", 70),
    ("cherry_wood", 71),
    ("dark_oak_wood", 72),
    ("mangrove_wood", 73),
    ("stripped_oak_wood", 74),
    ("stripped_spruce_wood", 75),
    ("stripped_birch_wood", 76),
    ("stripped_jungle_wood", 77),
    ("stripped_acacia_wood", 78),
    ("stripped_cherry_wood", 79),
    ("stripped_dark_oak_wood", 80),
    ("stripped_mangrove_wood", 81),
    ("oak_leaves", 82),
    ("spruce_leaves", 83),
    ("birch_leaves", 84),
    ("jungle_leaves", 85),
    ("acacia_leaves", 86),
    ("cherry_leaves", 87),
    ("dark_oak_leaves", 88),
    ("mangrove_leaves", 89),
    ("azalea_leaves", 90),
    ("flowering_azalea_leaves", 91),
    ("sponge", 92),
    ("wet_sponge", 93),
    ("glass", 94),
    ("lapis_ore", 95),
    ("deepslate_lapis_ore", 96),
    ("lapis_block", 97),
    ("dispenser", 98),
    ("sandstone", 99),
    ("chiseled_sandstone", 100),
    ("cut_sandstone", 101),
    ("note_block", 102),
    ("white_bed", 103),
    ("orange_bed", 104),
    ("magenta_bed", 105),
    ("light_blue_bed", 106),
    ("yellow_bed", 107),
    ("lime_bed", 108),
    ("pink_bed", 109),
    ("gray_bed", 110),
    ("light_gray_bed", 111),
    ("cyan_bed", 112),
    ("purple_bed", 113),
    ("blue_bed", 114),
    ("brown_bed", 115),
    ("green_bed", 116),
    ("red_bed", 117),
    ("black_bed", 118),
    ("powered_rail", 119),
    ("detector_rail", 120),
    ("sticky_piston", 121),
    ("cobweb", 122),
    ("short_grass", 123),
    ("fern", 124),
    ("dead_bush", 125),
    ("seagrass", 126),
    ("tall_seagrass", 127),
    ("piston", 128),
    ("piston_head", 129),
    ("white_wool", 130),
    ("orange_wool", 131),
    ("magenta_wool", 132),
    ("light_blue_wool", 133),
    ("yellow_wool", 134),
    ("lime_wool", 135),
    ("pink_wool", 136),
    ("gray_wool", 137),
    ("light_gray_wool", 138),
    ("cyan_wool", 139),
    ("purple_wool", 140),
    ("blue_wool", 141),
    ("brown_wool", 142),
    ("green_wool", 143),
    ("red_wool", 144),
    ("black_wool", 145),
    ("moving_piston", 146),
    ("dandelion", 147),
    ("torchflower", 148),
    ("poppy", 149),
    ("blue_orchid", 150),
    ("allium", 151),
    ("azure_bluet", 152),
    ("red_tulip", 153),
    ("orange_tulip", 154),
    ("white_tulip", 155),
    ("pink_tulip", 156),
    ("oxeye_daisy", 157),
    ("cornflower", 158),
    ("wither_rose", 159),
    ("lily_of_the_valley", 160),
    ("brown_mushroom", 161),
    ("red_mushroom", 162),
    ("gold_block", 163),
    ("iron_block", 164),
    ("bricks", 165),
    ("tnt", 166),
    ("bookshelf", 167),
    ("chiseled_bookshelf", 168),
    ("mossy_cobblestone", 169),
    ("obsidian", 170),
    ("torch", 171),
    ("wall_torch", 172),
    ("fire", 173),
    ("soul_fire", 174),
    ("spawner", 175),
    ("oak_stairs", 176),
    ("chest", 177),
    ("redstone_wire", 178),
    ("diamond_ore", 179),
    ("deepslate_diamond_ore", 180),
    ("diamond_block", 181),
    ("crafting_table", 182),
    ("wheat", 183),
    ("farmland", 184),
    ("furnace", 185),
    ("oak_sign", 186),
    ("spruce_sign", 187),
    ("birch_sign", 188),
    ("acacia_sign", 189),
    ("cherry_sign", 190),
    ("jungle_sign", 191),
    ("dark_oak_sign", 192),
    ("mangrove_sign", 193),
    ("bamboo_sign", 194),
    ("oak_door", 195),
    ("ladder", 196),
    ("rail", 197),
    ("cobblestone_stairs", 198),
    ("oak_wall_sign", 199),
    ("spruce_wall_sign", 200),
    ("birch_wall_sign", 201),
    ("acacia_wall_sign", 202),
    ("cherry_wall_sign", 203),
    ("jungle_wall_sign", 204),
    ("dark_oak_wall_sign", 205),
    ("mangrove_wall_sign", 206),
    ("bamboo_wall_sign", 207),
    ("oak_hanging_sign", 208),
    ("spruce_hanging_sign", 209),
    ("birch_hanging_sign", 210),
    ("acacia_hanging_sign", 211),
    ("cherry_hanging_sign", 212),
    ("jungle_hanging_sign", 213),
    ("dark_oak_hanging_sign", 214),
    ("crimson_hanging_sign", 215),
    ("warped_hanging_sign", 216),
    ("mangrove_hanging_sign", 217),
    ("bamboo_hanging_sign", 218),
    ("oak_wall_hanging_sign", 219),
    ("spruce_wall_hanging_sign", 220),
    ("birch_wall_hanging_sign", 221),
    ("acacia_wall_hanging_sign", 222),
    ("cherry_wall_hanging_sign", 223),
    ("jungle_wall_hanging_sign", 224),
    ("dark_oak_wall_hanging_sign", 225),
    ("mangrove_wall_hanging_sign", 226),
    ("crimson_wall_hanging_sign", 227),
    ("warped_wall_hanging_sign", 228),
    ("bamboo_wall_hanging_sign", 229),
    ("lever", 230),
    ("stone_pressure_plate", 231),
    ("iron_door", 232),
    ("oak_pressure_plate", 233),
    ("spruce_pressure_plate", 234),
    ("birch_pressure_plate", 235),
    ("jungle_pressure_plate", 236),
    ("acacia_pressure_plate", 237),
    ("cherry_pressure_plate", 238),
    ("dark_oak_pressure_plate", 239),
    ("mangrove_pressure_plate", 240),
    ("bamboo_pressure_plate", 241),
    ("redstone_ore", 242),
    ("deepslate_redstone_ore", 243),
    ("redstone_torch", 244),
    ("redstone_wall_torch", 245),
    ("stone_button", 246),
    ("snow", 247),
    ("ice", 248),
    ("snow_block", 249),
    ("cactus", 250),
    ("clay", 251),
    ("sugar_cane", 252),
    ("jukebox", 253),
    ("oak_fence", 254),
    ("netherrack", 255),
    ("soul_sand", 256),
    ("soul_soil", 257),
    ("basalt", 258),
    ("polished_basalt", 259),
    ("soul_torch", 260),
    ("soul_wall_torch", 261),
    ("glowstone", 262),
    ("nether_portal", 263),
    ("carved_pumpkin", 264),
    ("jack_o_lantern", 265),
    ("cake", 266),
    ("repeater", 267),
    ("white_stained_glass", 268),
    ("orange_stained_glass", 269),
    ("magenta_stained_glass", 270),
    ("light_blue_stained_glass", 271),
    ("yellow_stained_glass", 272),
    ("lime_stained_glass", 273),
    ("pink_stained_glass", 274),
    ("gray_stained_glass", 275),
    ("light_gray_stained_glass", 276),
    ("cyan_stained_glass", 277),
    ("purple_stained_glass", 278),
    ("blue_stained_glass", 279),
    ("brown_stained_glass", 280),
    ("green_stained_glass", 281),
    ("red_stained_glass", 282),
    ("black_stained_glass", 283),
    ("oak_trapdoor", 284),
    ("spruce_trapdoor", 285),
    ("birch_trapdoor", 286),
    ("jungle_trapdoor", 287),
    ("acacia_trapdoor", 288),
    ("cherry_trapdoor", 289),
    ("dark_oak_trapdoor", 290),
    ("mangrove_trapdoor", 291),
    ("bamboo_trapdoor", 292),
    ("stone_bricks", 293),
    ("mossy_stone_bricks", 294),
    ("cracked_stone_bricks", 295),
    ("chiseled_stone_bricks", 296),
    ("packed_mud", 297),
    ("mud_bricks", 298),
    ("infested_stone", 299),
    ("infested_cobblestone", 300),
    ("infested_stone_bricks", 301),
    ("infested_mossy_stone_bricks", 302),
    ("infested_cracked_stone_bricks", 303),
    ("infested_chiseled_stone_bricks", 304),
    ("brown_mushroom_block", 305),
    ("red_mushroom_block", 306),
    ("mushroom_stem", 307),
    ("iron_bars", 308),
    ("chain", 309),
    ("glass_pane", 310),
    ("pumpkin", 311),
    ("melon", 312),
    ("attached_pumpkin_stem", 313),
    ("attached_melon_stem", 314),
    ("pumpkin_stem", 315),
    ("melon_stem", 316),
    ("vine", 317),
    ("glow_lichen", 318),
    ("oak_fence_gate", 319),
    ("brick_stairs", 320),
    ("stone_brick_stairs", 321),
    ("mud_brick_stairs", 322),
    ("mycelium", 323),
    ("lily_pad", 324),
    ("nether_bricks", 325),
    ("nether_brick_fence", 326),
    ("nether_brick_stairs", 327),
    ("nether_wart", 328),
    ("enchanting_table", 329),
    ("brewing_stand", 330),
    ("cauldron", 331),
    ("water_cauldron", 332),
    ("lava_cauldron", 333),
    ("powder_snow_cauldron", 334),
    ("end_portal", 335),
    ("end_portal_frame", 336),
    ("end_stone", 337),
    ("dragon_egg", 338),
    ("redstone_lamp", 339),
    ("cocoa", 340),
    ("sandstone_stairs", 341),
    ("emerald_ore", 342),
    ("deepslate_emerald_ore", 343),
    ("ender_chest", 344),
    ("tripwire_hook", 345),
    ("tripwire", 346),
    ("emerald_block", 347),
    ("spruce_stairs", 348),
    ("birch_stairs", 349),
    ("jungle_stairs", 350),
    ("command_block", 351),
    ("beacon", 352),
    ("cobblestone_wall", 353),
    ("mossy_cobblestone_wall", 354),
    ("flower_pot", 355),
    ("potted_torchflower", 356),
    ("potted_oak_sapling", 357),
    ("potted_spruce_sapling", 358),
    ("potted_birch_sapling", 359),
    ("potted_jungle_sapling", 360),
    ("potted_acacia_sapling", 361),
    ("potted_cherry_sapling", 362),
    ("potted_dark_oak_sapling", 363),
    ("potted_mangrove_propagule", 364),
    ("potted_fern", 365),
    ("potted_dandelion", 366),
    ("potted_poppy", 367),
    ("potted_blue_orchid", 368),
    ("potted_allium", 369),
    ("potted_azure_bluet", 370),
    ("potted_red_tulip", 371),
    ("potted_orange_tulip", 372),
    ("potted_white_tulip", 373),
    ("potted_pink_tulip", 374),
    ("potted_oxeye_daisy", 375),
    ("potted_cornflower", 376),
    ("potted_lily_of_the_valley", 377),
    ("potted_wither_rose", 378),
    ("potted_red_mushroom", 379),
    ("potted_brown_mushroom", 380),
    ("potted_dead_bush", 381),
    ("potted_cactus", 382),
    ("carrots", 383),
    ("potatoes", 384),
    ("oak_button", 385),
    ("spruce_button", 386),
    ("birch_button", 387),
    ("jungle_button", 388),
    ("acacia_button", 389),
    ("cherry_button", 390),
    ("dark_oak_button", 391),
    ("mangrove_button", 392),
    ("bamboo_button", 393),
    ("skeleton_skull", 394),
    ("skeleton_wall_skull", 395),
    ("wither_skeleton_skull", 396),
    ("wither_skeleton_wall_skull", 397),
    ("zombie_head", 398),
    ("zombie_wall_head", 399),
    ("player_head", 400),
    ("player_wall_head", 401),
    ("creeper_head", 402),
    ("creeper_wall_head", 403),
    ("dragon_head", 404),
    ("dragon_wall_head", 405),
    ("piglin_head", 406),
    ("piglin_wall_head", 407),
    ("anvil", 408),
    ("chipped_anvil", 409),
    ("damaged_anvil", 410),
    ("trapped_chest", 411),
    ("light_weighted_pressure_plate", 412),
    ("heavy_weighted_pressure_plate", 413),
    ("comparator", 414),
    ("daylight_detector", 415),
    ("redstone_block", 416),
    ("nether_quartz_ore", 417),
    ("hopper", 418),
    ("quartz_block", 419),
    ("chiseled_quartz_block", 420),
    ("quartz_pillar", 421),
    ("quartz_stairs", 422),
    ("activator_rail", 423),
    ("dropper", 424),
    ("white_terracotta", 425),
    ("orange_terracotta", 426),
    ("magenta_terracotta", 427),
    ("light_blue_terracotta", 428),
    ("yellow_terracotta", 429),
    ("lime_terracotta", 430),
    ("pink_terracotta", 431),
    ("gray_terracotta", 432),
    ("light_gray_terracotta", 433),
    ("cyan_terracotta", 434),
    ("purple_terracotta", 435),
    ("blue_terracotta", 436),
    ("brown_terracotta", 437),
    ("green_terracotta", 438),
    ("red_terracotta", 439),
    ("black_terracotta", 440),
    ("white_stained_glass_pane", 441),
    ("orange_stained_glass_pane", 442),
    ("magenta_stained_glass_pane", 443),
    ("light_blue_stained_glass_pane", 444),
    ("yellow_stained_glass_pane", 445),
    ("lime_stained_glass_pane", 446),
    ("pink_stained_glass_pane", 447),
    ("gray_stained_glass_pane", 448),
    ("light_gray_stained_glass_pane", 449),
    ("cyan_stained_glass_pane", 450),
    ("purple_stained_glass_pane", 451),
    ("blue_stained_glass_pane", 452),
    ("brown_stained_glass_pane", 453),
    ("green_stained_glass_pane", 454),
    ("red_stained_glass_pane", 455),
    ("black_stained_glass_pane", 456),
    ("acacia_stairs", 457),
    ("cherry_stairs", 458),
    ("dark_oak_stairs", 459),
    ("mangrove_stairs", 460),
    ("bamboo_stairs", 461),
    ("bamboo_mosaic_stairs", 462),
    ("slime_block", 463),
    ("barrier", 464),
    ("light", 465),
    ("iron_trapdoor", 466),
    ("prismarine", 467),
    ("prismarine_bricks", 468),
    ("dark_prismarine", 469),
    ("prismarine_stairs", 470),
    ("prismarine_brick_stairs", 471),
    ("dark_prismarine_stairs", 472),
    ("prismarine_slab", 473),
    ("prismarine_brick_slab", 474),
    ("dark_prismarine_slab", 475),
    ("sea_lantern", 476),
    ("hay_block", 477),
    ("white_carpet", 478),
    ("orange_carpet", 479),
    ("magenta_carpet", 480),
    ("light_blue_carpet", 481),
    ("yellow_carpet", 482),
    ("lime_carpet", 483),
    ("pink_carpet", 484),
    ("gray_carpet", 485),
    ("light_gray_carpet", 486),
    ("cyan_carpet", 487),
    ("purple_carpet", 488),
    ("blue_carpet", 489),
    ("brown_carpet", 490),
    ("green_carpet", 491),
    ("red_carpet", 492),
    ("black_carpet", 493),
    ("terracotta", 494),
    ("coal_block", 495),
    ("packed_ice", 496),
    ("sunflower", 497),
    ("lilac", 498),
    ("rose_bush", 499),
    ("peony", 500),
    ("tall_grass", 501),
    ("large_fern", 502),
    ("white_banner", 503),
    ("orange_banner", 504),
    ("magenta_banner", 505),
    ("light_blue_banner", 506),
    ("yellow_banner", 507),
    ("lime_banner", 508),
    ("pink_banner", 509),
    ("gray_banner", 510),
    ("light_gray_banner", 511),
    ("cyan_banner", 512),
    ("purple_banner", 513),
    ("blue_banner", 514),
    ("brown_banner", 515),
    ("green_banner", 516),
    ("red_banner", 517),
    ("black_banner", 518),
    ("white_wall_banner", 519),
    ("orange_wall_banner", 520),
    ("magenta_wall_banner", 521),
    ("light_blue_wall_banner", 522),
    ("yellow_wall_banner", 523),
    ("lime_wall_banner", 524),
    ("pink_wall_banner", 525),
    ("gray_wall_banner", 526),
    ("light_gray_wall_banner", 527),
    ("cyan_wall_banner", 528),
    ("purple_wall_banner", 529),
    ("blue_wall_banner", 530),
    ("brown_wall_banner", 531),
    ("green_wall_banner", 532),
    ("red_wall_banner", 533),
    ("black_wall_banner", 534),
    ("red_sandstone", 535),
    ("chiseled_red_sandstone", 536),
    ("cut_red_sandstone", 537),
    ("red_sandstone_stairs", 538),
    ("oak_slab", 539),
    ("spruce_slab", 540),
    ("birch_slab", 541),
    ("jungle_slab", 542),
    ("acacia_slab", 543),
    ("cherry_slab", 544),
    ("dark_oak_slab", 545),
    ("mangrove_slab", 546),
    ("bamboo_slab", 547),
    ("bamboo_mosaic_slab", 548),
    ("stone_slab", 549),
    ("smooth_stone_slab", 550),
    ("sandstone_slab", 551),
    ("cut_sandstone_slab", 552),
    ("petrified_oak_slab", 553),
    ("cobblestone_slab", 554),
    ("brick_slab", 555),
    ("stone_brick_slab", 556),
    ("mud_brick_slab", 557),
    ("nether_brick_slab", 558),
    ("quartz_slab", 559),
    ("red_sandstone_slab", 560),
    ("cut_red_sandstone_slab", 561),
    ("purpur_slab", 562),
    ("smooth_stone", 563),
    ("smooth_sandstone", 564),
    ("smooth_quartz", 565),
    ("smooth_red_sandstone", 566),
    ("spruce_fence_gate", 567),
    ("birch_fence_gate", 568),
    ("jungle_fence_gate", 569),
    ("acacia_fence_gate", 570),
    ("cherry_fence_gate", 571),
    ("dark_oak_fence_gate", 572),
    ("mangrove_fence_gate", 573),
    ("bamboo_fence_gate", 574),
    ("spruce_fence", 575),
    ("birch_fence", 576),
    ("jungle_fence", 577),
    ("acacia_fence", 578),
    ("cherry_fence", 579),
    ("dark_oak_fence", 580),
    ("mangrove_fence", 581),
    ("bamboo_fence", 582),
    ("spruce_door", 583),
    ("birch_door", 584),
    ("jungle_door", 585),
    ("acacia_door", 586),
    ("cherry_door", 587),
    ("dark_oak_door", 588),
    ("mangrove_door", 589),
    ("bamboo_door", 590),
    ("end_rod", 591),
    ("chorus_plant", 592),
    ("chorus_flower", 593),
    ("purpur_block", 594),
    ("purpur_pillar", 595),
    ("purpur_stairs", 596),
    ("end_stone_bricks", 597),
    ("torchflower_crop", 598),
    ("pitcher_crop", 599),
    ("pitcher_plant", 600),
    ("beetroots", 601),
    ("dirt_path", 602),
    ("end_gateway", 603),
    ("repeating_command_block", 604),
    ("chain_command_block", 605),
    ("frosted_ice", 606),
    ("magma_block", 607),
    ("nether_wart_block", 608),
    ("red_nether_bricks", 609),
    ("bone_block", 610),
    ("structure_void", 611),
    ("observer", 612),
    ("shulker_box", 613),
    ("white_shulker_box", 614),
    ("orange_shulker_box", 615),
    ("magenta_shulker_box", 616),
    ("light_blue_shulker_box", 617),
    ("yellow_shulker_box", 618),
    ("lime_shulker_box", 619),
    ("pink_shulker_box", 620),
    ("gray_shulker_box", 621),
    ("light_gray_shulker_box", 622),
    ("cyan_shulker_box", 623),
    ("purple_shulker_box", 624),
    ("blue_shulker_box", 625),
    ("brown_shulker_box", 626),
    ("green_shulker_box", 627),
    ("red_shulker_box", 628),
    ("black_shulker_box", 629),
    ("white_glazed_terracotta", 630),
    ("orange_glazed_terracotta", 631),
    ("magenta_glazed_terracotta", 632),
    ("light_blue_glazed_terracotta", 633),
    ("yellow_glazed_terracotta", 634),
    ("lime_glazed_terracotta", 635),
    ("pink_glazed_terracotta", 636),
    ("gray_glazed_terracotta", 637),
    ("light_gray_glazed_terracotta", 638),
    ("cyan_glazed_terracotta", 639),
    ("purple_glazed_terracotta", 640),
    ("blue_glazed_terracotta", 641),
    ("brown_glazed_terracotta", 642),
    ("green_glazed_terracotta", 643),
    ("red_glazed_terracotta", 644),
    ("black_glazed_terracotta", 645),
    ("white_concrete", 646),
    ("orange_concrete", 647),
    ("magenta_concrete", 648),
    ("light_blue_concrete", 649),
    ("yellow_concrete", 650),
    ("lime_concrete", 651),
    ("pink_concrete", 652),
    ("gray_concrete", 653),
    ("light_gray_concrete", 654),
    ("cyan_concrete", 655),
    ("purple_concrete", 656),
    ("blue_concrete", 657),
    ("brown_concrete", 658),
    ("green_concrete", 659),
    ("red_concrete", 660),
    ("black_concrete", 661),
    ("white_concrete_powder", 662),
    ("orange_concrete_powder", 663),
    ("magenta_concrete_powder", 664),
    ("light_blue_concrete_powder", 665),
    ("yellow_concrete_powder", 666),
    ("lime_concrete_powder", 667),
    ("pink_concrete_powder", 668),
    ("gray_concrete_powder", 669),
    ("light_gray_concrete_powder", 670),
    ("cyan_concrete_powder", 671),
    ("purple_concrete_powder", 672),
    ("blue_concrete_powder", 673),
    ("brown_concrete_powder", 674),
    ("green_concrete_powder", 675),
    ("red_concrete_powder", 676),
    ("black_concrete_powder", 677),
    ("kelp", 678),
    ("kelp_plant", 679),
    ("dried_kelp_block", 680),
    ("turtle_egg", 681),
    ("sniffer_egg", 682),
    ("dead_tube_coral_block", 683),
    ("dead_brain_coral_block", 684),
    ("dead_bubble_coral_block", 685),
    ("dead_fire_coral_block", 686),
    ("dead_horn_coral_block", 687),
    ("tube_coral_block", 688),
    ("brain_coral_block", 689),
    ("bubble_coral_block", 690),
    ("fire_coral_block", 691),
    ("horn_coral_block", 692),
    ("dead_tube_coral", 693),
    ("dead_brain_coral", 694),
    ("dead_bubble_coral", 695),
    ("dead_fire_coral", 696),
    ("dead_horn_coral", 697),
    ("tube_coral", 698),
    ("brain_coral", 699),
    ("bubble_coral", 700),
    ("fire_coral", 701),
    ("horn_coral", 702),
    ("dead_tube_coral_fan", 703),
    ("dead_brain_coral_fan", 704),
    ("dead_bubble_coral_fan", 705),
    ("dead_fire_coral_fan", 706),
    ("dead_horn_coral_fan", 707),
    ("tube_coral_fan", 708),
    ("brain_coral_fan", 709),
    ("bubble_coral_fan", 710),
    ("fire_coral_fan", 711),
    ("horn_coral_fan", 712),
    ("dead_tube_coral_wall_fan", 713),
    ("dead_brain_coral_wall_fan", 714),
    ("dead_bubble_coral_wall_fan", 715),
    ("dead_fire_coral_wall_fan", 716),
    ("dead_horn_coral_wall_fan", 717),
    ("tube_coral_wall_fan", 718),
    ("brain_coral_wall_fan", 719),
    ("bubble_coral_wall_fan", 720),
    ("fire_coral_wall_fan", 721),
    ("horn_coral_wall_fan", 722),
    ("sea_pickle", 723),
    ("blue_ice", 724),
    ("conduit", 725),
    ("bamboo_sapling", 726),
    ("bamboo", 727),
    ("potted_bamboo", 728),
    ("void_air", 729),
    ("cave_air", 730),
    ("bubble_column", 731),
    ("polished_granite_stairs", 732),
    ("smooth_red_sandstone_stairs", 733),
    ("mossy_stone_brick_stairs", 734),
    ("polished_diorite_stairs", 735),
    ("mossy_cobblestone_stairs", 736),
    ("end_stone_brick_stairs", 737),
    ("stone_stairs", 738),
    ("smooth_sandstone_stairs", 739),
    ("smooth_quartz_stairs", 740),
    ("granite_stairs", 741),
    ("andesite_stairs", 742),
    ("red_nether_brick_stairs", 743),
    ("polished_andesite_stairs", 744),
    ("diorite_stairs", 745),
    ("polished_granite_slab", 746),
    ("smooth_red_sandstone_slab", 747),
    ("mossy_stone_brick_slab", 748),
    ("polished_diorite_slab", 749),
    ("mossy_cobblestone_slab", 750),
    ("end_stone_brick_slab", 751),
    ("smooth_sandstone_slab", 752),
    ("smooth_quartz_slab", 753),
    ("granite_slab", 754),
    ("andesite_slab", 755),
    ("red_nether_brick_slab", 756),
    ("polished_andesite_slab", 757),
    ("diorite_slab", 758),
    ("brick_wall", 759),
    ("prismarine_wall", 760),
    ("red_sandstone_wall", 761),
    ("mossy_stone_brick_wall", 762),
    ("granite_wall", 763),
    ("stone_brick_wall", 764),
    ("mud_brick_wall", 765),
    ("nether_brick_wall", 766),
    ("andesite_wall", 767),
    ("red_nether_brick_wall", 768),
    ("sandstone_wall", 769),
    ("end_stone_brick_wall", 770),
    ("diorite_wall", 771),
    ("scaffolding", 772),
    ("loom", 773),
    ("barrel", 774),
    ("smoker", 775),
    ("blast_furnace", 776),
    ("cartography_table", 777),
    ("fletching_table", 778),
    ("grindstone", 779),
    ("lectern", 780),
    ("smithing_table", 781),
    ("stonecutter", 782),
    ("bell", 783),
    ("lantern", 784),
    ("soul_lantern", 785),
    ("campfire", 786),
    ("soul_campfire", 787),
    ("sweet_berry_bush", 788),
    ("warped_stem", 789),
    ("stripped_warped_stem", 790),
    ("warped_hyphae", 791),
    ("stripped_warped_hyphae", 792),
    ("warped_nylium", 793),
    ("warped_fungus", 794),
    ("warped_wart_block", 795),
    ("warped_roots", 796),
    ("nether_sprouts", 797),
    ("crimson_stem", 798),
    ("stripped_crimson_stem", 799),
    ("crimson_hyphae", 800),
    ("stripped_crimson_hyphae", 801),
    ("crimson_nylium", 802),
    ("crimson_fungus", 803),
    ("shroomlight", 804),
    ("weeping_vines", 805),
    ("weeping_vines_plant", 806),
    ("twisting_vines", 807),
    ("twisting_vines_plant", 808),
    ("crimson_roots", 809),
    ("crimson_planks", 810),
    ("warped_planks", 811),
    ("crimson_slab", 812),
    ("warped_slab", 813),
    ("crimson_pressure_plate", 814),
    ("warped_pressure_plate", 815),
    ("crimson_fence", 816),
    ("warped_fence", 817),
    ("crimson_trapdoor", 818),
    ("warped_trapdoor", 819),
    ("crimson_fence_gate", 820),
    ("warped_fence_gate", 821),
    ("crimson_stairs", 822),
    ("warped_stairs", 823),
    ("crimson_button", 824),
    ("warped_button", 825),
    ("crimson_door", 826),
    ("warped_door", 827),
    ("crimson_sign", 828),
    ("warped_sign", 829),
    ("crimson_wall_sign", 830),
    ("warped_wall_sign", 831),
    ("structure_block", 832),
    ("jigsaw", 833),
    ("composter", 834),
    ("target", 835),
    ("bee_nest", 836),
    ("beehive", 837),
    ("honey_block", 838),
    ("honeycomb_block", 839),
    ("netherite_block", 840),
    ("ancient_debris", 841),
    ("crying_obsidian", 842),
    ("respawn_anchor", 843),
    ("potted_crimson_fungus", 844),
    ("potted_warped_fungus", 845),
    ("potted_crimson_roots", 846),
    ("potted_warped_roots", 847),
    ("lodestone", 848),
    ("blackstone", 849),
    ("blackstone_stairs", 850),
    ("blackstone_wall", 851),
    ("blackstone_slab", 852),
    ("polished_blackstone", 853),
    ("polished_blackstone_bricks", 854),
    ("cracked_polished_blackstone_bricks", 855),
    ("chiseled_polished_blackstone", 856),
    ("polished_blackstone_brick_slab", 857),
    ("polished_blackstone_brick_stairs", 858),
    ("polished_blackstone_brick_wall", 859),
    ("gilded_blackstone", 860),
    ("polished_blackstone_stairs", 861),
    ("polished_blackstone_slab", 862),
    ("polished_blackstone_pressure_plate", 863),
    ("polished_blackstone_button", 864),
    ("polished_blackstone_wall", 865),
    ("chiseled_nether_bricks", 866),
    ("cracked_nether_bricks", 867),
    ("quartz_bricks", 868),
    ("candle", 869),
    ("white_candle", 870),
    ("orange_candle", 871),
    ("magenta_candle", 872),
    ("light_blue_candle", 873),
    ("yellow_candle", 874),
    ("lime_candle", 875),
    ("pink_candle", 876),
    ("gray_candle", 877),
    ("light_gray_candle", 878),
    ("cyan_candle", 879),
    ("purple_candle", 880),
    ("blue_candle", 881),
    ("brown_candle", 882),
    ("green_candle", 883),
    ("red_candle", 884),
    ("black_candle", 885),
    ("candle_cake", 886),
    ("white_candle_cake", 887),
    ("orange_candle_cake", 888),
    ("magenta_candle_cake", 889),
    ("light_blue_candle_cake", 890),
    ("yellow_candle_cake", 891),
    ("lime_candle_cake", 892),
    ("pink_candle_cake", 893),
    ("gray_candle_cake", 894),
    ("light_gray_candle_cake", 895),
    ("cyan_candle_cake", 896),
    ("purple_candle_cake", 897),
    ("blue_candle_cake", 898),
    ("brown_candle_cake", 899),
    ("green_candle_cake", 900),
    ("red_candle_cake", 901),
    ("black_candle_cake", 902),
    ("amethyst_block", 903),
    ("budding_amethyst", 904),
    ("amethyst_cluster", 905),
    ("large_amethyst_bud", 906),
    ("medium_amethyst_bud", 907),
    ("small_amethyst_bud", 908),
    ("tuff", 909),
    ("tuff_slab", 910),
    ("tuff_stairs", 911),
    ("tuff_wall", 912),
    ("polished_tuff", 913),
    ("polished_tuff_slab", 914),
    ("polished_tuff_stairs", 915),
    ("polished_tuff_wall", 916),
    ("chiseled_tuff", 917),
    ("tuff_bricks", 918),
    ("tuff_brick_slab", 919),
    ("tuff_brick_stairs", 920),
    ("tuff_brick_wall", 921),
    ("chiseled_tuff_bricks", 922),
    ("calcite", 923),
    ("tinted_glass", 924),
    ("powder_snow", 925),
    ("sculk_sensor", 926),
    ("calibrated_sculk_sensor", 927),
    ("sculk", 928),
    ("sculk_vein", 929),
    ("sculk_catalyst", 930),
    ("sculk_shrieker", 931),
    ("copper_block", 932),
    ("exposed_copper", 933),
    ("weathered_copper", 934),
    ("oxidized_copper", 935),
    ("copper_ore", 936),
    ("deepslate_copper_ore", 937),
    ("oxidized_cut_copper", 938),
    ("weathered_cut_copper", 939),
    ("exposed_cut_copper", 940),
    ("cut_copper", 941),
    ("oxidized_chiseled_copper", 942),
    ("weathered_chiseled_copper", 943),
    ("exposed_chiseled_copper", 944),
    ("chiseled_copper", 945),
    ("waxed_oxidized_chiseled_copper", 946),
    ("waxed_weathered_chiseled_copper", 947),
    ("waxed_exposed_chiseled_copper", 948),
    ("waxed_chiseled_copper", 949),
    ("oxidized_cut_copper_stairs", 950),
    ("weathered_cut_copper_stairs", 951),
    ("exposed_cut_copper_stairs", 952),
    ("cut_copper_stairs", 953),
    ("oxidized_cut_copper_slab", 954),
    ("weathered_cut_copper_slab", 955),
    ("exposed_cut_copper_slab", 956),
    ("cut_copper_slab", 957),
    ("waxed_copper_block", 958),
    ("waxed_weathered_copper", 959),
    ("waxed_exposed_copper", 960),
    ("waxed_oxidized_copper", 961),
    ("waxed_oxidized_cut_copper", 962),
    ("waxed_weathered_cut_copper", 963),
    ("waxed_exposed_cut_copper", 964),
    ("waxed_cut_copper", 965),
    ("waxed_oxidized_cut_copper_stairs", 966),
    ("waxed_weathered_cut_copper_stairs", 967),
    ("waxed_exposed_cut_copper_stairs", 968),
    ("waxed_cut_copper_stairs", 969),
    ("waxed_oxidized_cut_copper_slab", 970),
    ("waxed_weathered_cut_copper_slab", 971),
    ("waxed_exposed_cut_copper_slab", 972),
    ("waxed_cut_copper_slab", 973),
    ("copper_door", 974),
    ("exposed_copper_door", 975),
    ("oxidized_copper_door", 976),
    ("weathered_copper_door", 977),
    ("waxed_copper_door", 978),
    ("waxed_exposed_copper_door", 979),
    ("waxed_oxidized_copper_door", 980),
    ("waxed_weathered_copper_door", 981),
    ("copper_trapdoor", 982),
    ("exposed_copper_trapdoor", 983),
    ("oxidized_copper_trapdoor", 984),
    ("weathered_copper_trapdoor", 985),
    ("waxed_copper_trapdoor", 986),
    ("waxed_exposed_copper_trapdoor", 987),
    ("waxed_oxidized_copper_trapdoor", 988),
    ("waxed_weathered_copper_trapdoor", 989),
    ("copper_grate", 990),
    ("exposed_copper_grate", 991),
    ("weathered_copper_grate", 992),
    ("oxidized_copper_grate", 993),
    ("waxed_copper_grate", 994),
    ("waxed_exposed_copper_grate", 995),
    ("waxed_weathered_copper_grate", 996),
    ("waxed_oxidized_copper_grate", 997),
    ("copper_bulb", 998),
    ("exposed_copper_bulb", 999),
    ("weathered_copper_bulb", 1000),
    ("oxidized_copper_bulb", 1001),
    ("waxed_copper_bulb", 1002),
    ("waxed_exposed_copper_bulb", 1003),
    ("waxed_weathered_copper_bulb", 1004),
    ("waxed_oxidized_copper_bulb", 1005),
    ("lightning_rod", 1006),
    ("pointed_dripstone", 1007),
    ("dripstone_block", 1008),
    ("cave_vines", 1009),
    ("cave_vines_plant", 1010),
    ("spore_blossom", 1011),
    ("azalea", 1012),
    ("flowering_azalea", 1013),
    ("moss_carpet", 1014),
    ("pink_petals", 1015),
    ("moss_block", 1016),
    ("big_dripleaf", 1017),
    ("big_dripleaf_stem", 1018),
    ("small_dripleaf", 1019),
    ("hanging_roots", 1020),
    ("rooted_dirt", 1021),
    ("mud", 1022),
    ("deepslate", 1023),
    ("cobbled_deepslate", 1024),
    ("cobbled_deepslate_stairs", 1025),
    ("cobbled_deepslate_slab", 1026),
    ("cobbled_deepslate_wall", 1027),
    ("polished_deepslate", 1028),
    ("polished_deepslate_stairs", 1029),
    ("polished_deepslate_slab", 1030),
    ("polished_deepslate_wall", 1031),
    ("deepslate_tiles", 1032),
    ("deepslate_tile_stairs", 1033),
    ("deepslate_tile_slab", 1034),
    ("deepslate_tile_wall", 1035),
    ("deepslate_bricks", 1036),
    ("deepslate_brick_stairs", 1037),
    ("deepslate_brick_slab", 1038),
    ("deepslate_brick_wall", 1039),
    ("chiseled_deepslate", 1040),
    ("cracked_deepslate_bricks", 1041),
    ("cracked_deepslate_tiles", 1042),
    ("infested_deepslate", 1043),
    ("smooth_basalt", 1044),
    ("raw_iron_block", 1045),
    ("raw_copper_block", 1046),
    ("raw_gold_block", 1047),
    ("potted_azalea_bush", 1048),
    ("potted_flowering_azalea_bush", 1049),
    ("ochre_froglight", 1050),
    ("verdant_froglight", 1051),
    ("pearlescent_froglight", 1052),
    ("frogspawn", 1053),
    ("reinforced_deepslate", 1054),
    ("decorated_pot", 1055),
    ("crafter", 1056),
    ("trial_spawner", 1057),
    ("vault", 1058),
    ("heavy_core", 1059),
];

/// The block type ID of a block name such as "stone".
pub fn block_id(name: &str) -> Option<i32> {
    BLOCK_IDS.iter().find(|(n, _)| *n == name).map(|(_, id)| *id)
}
