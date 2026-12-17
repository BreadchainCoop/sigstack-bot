import type { SiteContent } from './types';

/** Monthly prices, shared by the Plans offers and the FAQ so they cannot drift. */
const PRICE_3_GROUPS = '$10';
const PRICE_10_GROUPS = '$25';
const PRICE_3_GROUPS_YEARLY = '$100';
const PRICE_10_GROUPS_YEARLY = '$250';
const PRICE_3_GROUPS_LIFETIME = '$299';
const PRICE_10_GROUPS_LIFETIME = '$749';

export const es: SiteContent = {
	meta: {
		siteName: 'Sigstack',
		tagline: 'Traducción privada para grupos de Signal',
		description:
			'Sigstack es un bot de traducción privado para chats grupales de Signal. Traduce los mensajes automáticamente, le da a cada idioma su propio hilo y convierte los mensajes de voz en texto, todo dentro de hardware sellado.'
	},
	pages: {
		home: {
			title: '¿Tu grupo de Signal habla más de un idioma?',
			lead: 'Sigstack es un bot de traducción privado para grupos de Signal. Traduce el chat en tiempo real, le da a cada idioma su propio hilo y convierte los mensajes de voz en texto, todo dentro de hardware sellado que el proveedor de la nube no puede leer.',
			notChat:
				'Sigstack no es un chatbot. Traduce y transcribe dentro de Signal, para que puedas coordinar grupos multilingües sin salir de la app.'
		},
		features: {
			title: 'Funciones',
			lead: 'Elige la forma que mejor le quede a tu grupo de Signal. La traducción en el chat mantiene un solo chat bilingüe con respuestas citadas; Language Threads mantiene un grupo central multilingüe con un canal para cada idioma; la transcripción convierte las notas de voz en texto. Language Threads y la traducción automática en el chat no pueden funcionar al mismo tiempo, así que elige un modo de traducción. La transcripción de voz se puede combinar con cualquiera de los dos.',
			sections: [
				{
					id: 'in-chat',
					title: 'Traducción en el chat',
					blurb:
						'Un solo grupo bilingüe. El bot responde citando cada mensaje en el otro idioma, en el mismo hilo.',
					lead: 'Si tu campaña o grupo de ayuda mutua es bilingüe y quiere quedarse en un solo chat de Signal, el bot responde a cada mensaje citándolo en el otro idioma. Quienes hablan un solo idioma siguen la conversación en el mismo hilo: sin grupos paralelos y sin que nadie de la organización tenga que publicar todo dos veces. La traducción automática admite 30 idiomas detectables (!list-langs-in-chat); al citar un mensaje con !translate puedes traducirlo a cualquier idioma de Language Threads (!list-langs).'
				},
				{
					id: 'language-threads',
					title: 'Language Threads',
					blurb:
						'Un chat principal multilingüe y un grupo paralelo para cada idioma. La mejor opción por defecto para organizarse en varios idiomas.',
					lead: 'Mantén un grupo de Signal multilingüe como centro de tu campaña o red de ayuda mutua, y dale a cada idioma su propio canal. Quienes organizan y las personas bilingües publican en el grupo principal; quienes prefieren español, inglés, euskera, suajili u otro idioma se unen a un Language Thread y leen y responden en ese idioma, sin que nadie tenga que publicar todo dos veces a mano. Language Threads admite 32 idiomas (!list-langs), más que la traducción automática en el chat.'
				},
				{
					id: 'transcription',
					title: 'Transcripción',
					blurb:
						'Convierte las notas de voz en texto dentro del grupo. Funciona con cualquiera de los dos modos de traducción.',
					lead: 'Cuando alguien manda una nota de voz, el bot puede publicar una transcripción en texto para que quienes no pueden escucharla también sepan qué está pasando. Actívala en modo automático o cita una nota para transcribirla una sola vez; las transcripciones funcionan en los mismos grupos que tus productos de traducción.'
				}
			]
		},
		privacy: {
			title: 'Privacidad y confianza',
			lead: 'Sigstack funciona en un entorno de ejecución confiable (TEE): hardware sellado que el proveedor de la nube no puede leer. La privacidad la garantiza el chip, no solo una política.',
			sections: [
				{
					id: 'what-is-a-tee',
					title: '¿Qué es un TEE?',
					lead: 'Un TEE, o entorno de ejecución confiable, es una zona cerrada dentro del procesador del servidor. El código y los mensajes que están ahí permanecen cifrados en la memoria por el propio chip, así que la empresa que opera el servidor no puede ver lo que hay adentro.'
				},
				{
					id: 'how-sigstack',
					title: 'Cómo lo usa Sigstack',
					lead: 'Un número de Signal en un TEE. El texto y la voz se descifran solo ahí adentro. La traducción y la transcripción también se hacen en hardware sellado, y los mensajes de voz solo salen como audio, sin los metadatos de Signal.'
				},
				{
					id: 'promise-vs-proof',
					title: 'Promesa o prueba',
					lead: 'Muchos servicios te piden que confíes en una política de privacidad. Nosotros usamos aislamiento por hardware que puedes poner a prueba en Signal con !verify.'
				},
				{
					id: 'limits',
					title: 'Límites',
					lead: 'Las personas del grupo siguen viendo todas las publicaciones, incluidas las respuestas de Sigstack. Quienes operan el servicio pueden ver metadatos como la hora, el tamaño de los mensajes y los números de teléfono, pero no el contenido. El servicio de traducción y transcripción procesa el texto y el audio de los mensajes para hacer su trabajo. !verify demuestra qué código ejecuta Sigstack; no cubre el código propio del servicio de traducción. Encontrarás todos los detalles en la Política de privacidad.'
				}
			]
		},
		faq: {
			title: 'Preguntas frecuentes',
			lead: 'Cómo funciona Sigstack, cuánto cuesta y cómo el hardware sellado mantiene privados los mensajes de tu grupo.',
			groups: [
				{
					id: 'basics',
					title: 'Lo básico',
					items: [
						{
							q: '¿Qué es Sigstack?',
							a: [
								'Sigstack es un bot que agregas a un grupo de Signal. Traduce los mensajes para que personas que hablan idiomas distintos puedan seguir la misma conversación, y convierte los mensajes de voz en texto.',
								'Funciona dentro de hardware sellado, así que la empresa que aloja el servidor no puede leer tus mensajes.'
							]
						},
						{
							q: '¿Sigstack es un chatbot?',
							a: [
								'No. No se conversa con él. Solo actúa sobre las funciones que tu grupo activa: traducir mensajes, manejar Language Threads y transcribir mensajes de voz. Comandos como `!help` muestran sus menús.'
							]
						},
						{
							q: '¿Cómo funciona la traducción?',
							a: [
								'Sigstack envía cada mensaje a modelos de traducción automática y de reconocimiento de voz. Esos modelos también funcionan en hardware sellado, y a los mensajes de voz se les quitan los metadatos de Signal antes de transcribirlos.',
								'La traducción automática puede equivocarse, sobre todo con modismos, nombres y mensajes muy cortos. Si algo es importante, confírmalo con la persona que lo escribió.'
							]
						},
						{
							q: '¿Cuál es la diferencia entre la traducción en el chat y Language Threads?',
							a: [
								'La traducción en el chat mantiene a todo el mundo en un solo grupo. Sigstack responde a cada mensaje con una traducción, citando el original. Actívala para todo el grupo con `!translate-all-on es en`, o solo para tus propios mensajes con `!translate-me-on`.',
								'Language Threads mantiene tu grupo principal como centro y le da a cada idioma su propio grupo paralelo. Quien prefiere el español manda `!translate-me-thread es`, lee todo en español ahí, y sus respuestas vuelven traducidas al grupo principal.',
								'Un grupo usa uno u otro, no los dos. La transcripción de voz funciona con cualquiera de ellos.'
							]
						},
						{
							q: '¿Qué idiomas están disponibles?',
							a: [
								'Language Threads admite 32 idiomas, y la traducción automática en el chat admite 30. Manda `!list-langs` o `!list-langs-in-chat` en Signal para ver las listas actualizadas, o consulta Funciones más arriba.'
							]
						},
						{
							q: '¿Cómo funciona la transcripción de voz?',
							a: [
								'Está apagada hasta que la actives. Manda `!transcribe-on` para transcribir todos los mensajes de voz del grupo, o cita un solo mensaje de voz y manda `!transcribe`. El texto aparece como respuesta debajo del mensaje de voz.'
							]
						}
					]
				},
				{
					id: 'setup',
					title: 'Cómo empezar',
					items: [
						{
							q: '¿Cómo agrego Sigstack a mi grupo?',
							a: [
								'Suscríbete en la página de Planes. Manda `!link` y tu código a Sigstack en un mensaje directo, invita a Sigstack a tu grupo de Signal y luego manda `!enable-sigstack` en ese grupo. La página Primeros pasos explica cada paso.'
							]
						},
						{
							q: '¿Todas las personas del grupo necesitan una cuenta o una suscripción?',
							a: [
								'No. Una persona se suscribe y activa el grupo, y todas las personas de ese grupo pueden usar todas las funciones. Nadie más tiene que instalar nada ni registrarse.'
							]
						},
						{
							q: '¿Cuánto cuesta?',
							a: [
								`Los planes mensuales cuestan ${PRICE_3_GROUPS} al mes para hasta tres grupos, o ${PRICE_10_GROUPS} al mes para hasta diez. Los planes anuales cuestan ${PRICE_3_GROUPS_YEARLY} y ${PRICE_10_GROUPS_YEARLY} al año, lo que equivale a dos meses gratis.`,
								`Por tiempo limitado también hay un plan vitalicio: pagas una sola vez, ${PRICE_3_GROUPS_LIFETIME} o ${PRICE_10_GROUPS_LIFETIME}, sin renovaciones. Consulta la página de Planes para ver los detalles.`
							]
						},
						{
							q: '¿Cómo desactivo funciones o quito a Sigstack?',
							a: [
								'Manda `!translate-all-off`, `!translate-me-off` o `!transcribe-off` para desactivar una función, o `!leave` para salir de un Language Thread. También puedes sacar a Sigstack del grupo como a cualquier otro miembro.'
							]
						}
					]
				},
				{
					id: 'privacy',
					title: 'Privacidad y TEE',
					items: [
						{
							q: '¿Qué es un TEE?',
							a: [
								'Un entorno de ejecución confiable (TEE) es una zona aislada dentro del procesador de una computadora. El código que se ejecuta ahí trabaja con datos en una memoria que el propio chip mantiene cifrada.',
								'Todo lo que está fuera de esa zona, incluido el sistema operativo y la empresa dueña del servidor, solo ve datos cifrados. Ni siquiera alguien con control total de la máquina puede leer lo que el TEE está procesando.'
							]
						},
						{
							q: '¿Cómo mantiene un TEE la privacidad de mis mensajes?',
							a: [
								'Los mensajes de Signal tienen cifrado de extremo a extremo, y Sigstack es miembro de tu grupo, así que tiene que descifrar los mensajes para traducirlos. Solo lo hace dentro del TEE.',
								'Eso significa que tus mensajes solo se pueden leer en memoria sellada, y solo durante el tiempo que toma traducirlos o transcribirlos. El proveedor de la nube, las personas con acceso al servidor y cualquiera que logre entrar al servidor solo ven datos cifrados. Los modelos de traducción y transcripción también funcionan en hardware sellado.'
							]
						},
						{
							q: '¿Las personas que operan Sigstack pueden leer mis mensajes?',
							a: [
								'No. El contenido de los mensajes solo se descifra dentro del TEE, y nosotros no podemos ver adentro. Podemos ver metadatos técnicos, como cuándo llegan los mensajes, qué tamaño tienen y qué cuentas de Signal participan, pero no lo que dicen.'
							]
						},
						{
							q: '¿Cómo puedo comprobarlo por mi cuenta?',
							a: [
								'Manda `!verify` seguido de cualquier texto en un grupo donde esté Sigstack. Te responde con una atestación: un informe firmado por el procesador que demuestra qué código se está ejecutando dentro del TEE. Cualquiera puede comparar ese informe con el código abierto que Sigstack publica.',
								'Una política de privacidad es una promesa. Una atestación es una prueba que puedes comprobar.'
							]
						},
						{
							q: '¿Sigstack guarda mis mensajes?',
							a: [
								'No. Lee un mensaje, publica la traducción o la transcripción y no guarda una copia. Sí guarda, cifrada, tu configuración, como qué funciones están activas y a qué Language Threads te uniste, para que no se pierda si se reinicia.'
							]
						},
						{
							q: '¿Cuáles son los límites de esta protección?',
							a: [
								'Todas las personas del grupo ven las respuestas de Sigstack, igual que cualquier otro mensaje. Un TEE protege los datos mientras se procesan. No oculta metadatos como la hora o el tamaño de los mensajes, y depende de que el diseño del fabricante del chip sea sólido. `!verify` demuestra el código propio de Sigstack; el hardware del servicio de traducción está sellado, pero su código no queda cubierto por esa comprobación.',
								'La Política de privacidad tiene todos los detalles.'
							]
						}
					]
				}
			]
		},
		getStarted: {
			title: 'Primeros pasos',
			lead: 'Paga o canjea un código alfa, vincula tu cuenta de Signal, invita a Sigstack y luego activa cada grupo. Todas las personas de un grupo activado tienen acceso a todas las funciones.',
			eyebrow: 'Configuración',
			steps: [
				{
					title: 'Suscríbete o canjea un código alfa',
					body: 'En Planes, elige Suscribirse para obtener un paquete de acceso total, o canjea un código alfa. Recibirás un código de vinculación en la página de confirmación o en la página alfa.'
				},
				{
					title: 'Vincula en Signal',
					body: 'Abre un mensaje directo con Sigstack y manda !link <code> (lo encuentras en la página de confirmación del pago o al canjear tu código alfa). Al vincular conectas tu cuenta de Signal; no es lo mismo que invitar al bot a un grupo.'
				},
				{
					title: 'Invita a Sigstack',
					body: 'Crea o abre un grupo de Signal e invita a Sigstack (acepta la invitación automáticamente). Invitarlo no activa ninguna función hasta que vincules tu cuenta y actives el grupo.'
				},
				{
					title: 'Activa el grupo',
					body: 'En ese grupo, manda !enable-sigstack para que todas las personas del chat puedan usar Language Threads, la traducción en el chat y la transcripción. Después, manda !help para ver los menús de funciones.'
				}
			],
			hubCommandsHeading: 'Comandos principales',
			hubCommands: [
				{
					command: '!help / !info',
					where: 'Cualquier chat',
					effect: 'Menús principales de Sigstack'
				},
				{
					command: '!privacy',
					where: 'Cualquier chat',
					effect: 'Privacidad, TEE y !verify en una sola respuesta'
				},
				{
					command: '!translation-threads',
					where: 'Cualquier chat',
					effect: 'Menú de Language Threads'
				},
				{
					command: '!translation-in-chat',
					where: 'Cualquier chat',
					effect: 'Menú de traducción en el chat'
				},
				{
					command: '!transcription',
					where: 'Cualquier chat',
					effect: 'Menú de transcripción de voz'
				}
			]
		},
		plans: {
			title: 'Planes',
			lead: 'Empieza con un código alfa o suscríbete para tener acceso total en tus grupos de Signal. Todas las personas de un grupo activado tienen Language Threads, traducción en el chat y transcripción.',
			alphaBand: {
				eyebrow: 'Alfa',
				title: 'Prueba Sigstack gratis con un código alfa',
				lead: 'Acceso total durante 90 días, sin pagar. Canjea tu código, agrega Sigstack a un grupo de Signal y manda allí `!enable-sigstack <código>`.',
				ctaLabel: 'Canjear código alfa'
			},
			paid: {
				eyebrow: 'Suscripción',
				title: 'Paquetes de acceso total',
				lead: 'Una sola suscripción desbloquea todas las funciones para todas las personas de los grupos que actives.',
				note: 'Language Threads y la traducción automática en el chat no pueden funcionar al mismo tiempo, así que elige un modo de traducción. La voz funciona con cualquiera de los dos.',
				offers: [
					{
						id: 'all-access-3',
						name: 'Acceso total · 3 grupos',
						badge: 'Hasta 3 grupos',
						blurb:
							'Activa Sigstack en hasta tres grupos de Signal. Todas las personas de esos chats tienen todas las funciones.',
						priceLabel: PRICE_3_GROUPS,
						period: '/mes',
						ctaLabel: 'Suscribirse'
					},
					{
						id: 'all-access-10',
						name: 'Acceso total · 10 grupos',
						badge: 'Hasta 10 grupos',
						blurb:
							'El mismo acceso total para organizaciones más grandes: hasta diez grupos, con todas sus personas incluidas.',
						priceLabel: PRICE_10_GROUPS,
						period: '/mes',
						ctaLabel: 'Suscribirse',
						featured: true
					}
				],
				yearlyOffers: [
					{
						id: 'all-access-3-yearly',
						name: 'Acceso total · 3 grupos',
						badge: 'Hasta 3 grupos',
						blurb:
							'Activa Sigstack en hasta tres grupos de Signal. Todas las personas de esos chats tienen todas las funciones.',
						priceLabel: PRICE_3_GROUPS_YEARLY,
						period: '/año',
						ctaLabel: 'Suscribirse anualmente'
					},
					{
						id: 'all-access-10-yearly',
						name: 'Acceso total · 10 grupos',
						badge: 'Hasta 10 grupos',
						blurb:
							'El mismo acceso total para organizaciones más grandes: hasta diez grupos, con todas sus personas incluidas.',
						priceLabel: PRICE_10_GROUPS_YEARLY,
						period: '/año',
						ctaLabel: 'Suscribirse anualmente',
						featured: true
					}
				],
				billing: {
					label: 'Facturación',
					monthly: 'Mensual',
					yearly: 'Anual',
					yearlyNote: '2 meses gratis'
				},
				refundSummary:
					'Cancela cuando quieras y mantén el acceso hasta el final del periodo que pagaste. Los pagos no son reembolsables, salvo algunas excepciones.',
				refundLinkLabel: 'Política de reembolsos',
				ctaLoadingLabel: 'Iniciando el pago…',
				checkoutNotConfigured:
					'El pago no está configurado en esta versión del sitio. Define PUBLIC_COMMERCE_API_BASE_URL y vuelve a desplegar.',
				checkoutFailed: 'No se pudo iniciar el pago. Inténtalo de nuevo en un momento.'
			},
			lifetime: {
				eyebrow: 'Oferta limitada',
				title: 'Acceso vitalicio',
				lead: 'Paga una sola vez en lugar de cada mes. Esta es una oferta limitada: solo está disponible mientras aparezca en esta página, y podemos terminarla en cualquier momento.',
				terms:
					'Venta final: no es reembolsable, salvo en los casos indicados en la Política de reembolsos. “Vitalicio” significa mientras Sigstack siga operando, con el mismo límite de grupos y el mismo uso razonable que los demás planes.',
				offers: [
					{
						id: 'lifetime-3',
						name: 'Vitalicio · 3 grupos',
						badge: 'Hasta 3 grupos',
						blurb:
							'Paga una sola vez y mantén Sigstack en hasta tres grupos de Signal, sin renovaciones.',
						priceLabel: PRICE_3_GROUPS_LIFETIME,
						period: ' pago único',
						ctaLabel: 'Comprar acceso vitalicio'
					},
					{
						id: 'lifetime-10',
						name: 'Vitalicio · 10 grupos',
						badge: 'Hasta 10 grupos',
						blurb:
							'Paga una sola vez y mantén Sigstack en hasta diez grupos de Signal, sin renovaciones.',
						priceLabel: PRICE_10_GROUPS_LIFETIME,
						period: ' pago único',
						ctaLabel: 'Comprar acceso vitalicio',
						featured: true
					}
				]
			},
			footnote:
				'El acceso alfa es gratis con un código. Al suscribirte se abre Stripe Checkout; después del pago, manda !link en un mensaje directo de Signal, invita a Sigstack y luego manda !enable-sigstack. Primeros pasos explica todo el proceso.'
		},
		checkoutSuccess: {
			title: 'Ya tienes tu suscripción',
			lead: 'Ahora vincula Sigstack con tu cuenta de Signal para que tu plan se active en el chat.',
			eyebrow: 'Pago',
			planPurchased: 'Plan comprado: {plan}.',
			planPurchasedGeneric: 'Tu plan está listo.',
			linkHeading: 'Vincula en Signal',
			linkBody: 'Copia el comando, abre Sigstack, pégalo y envíalo en un mensaje directo.',
			copyLabel: 'Copiar comando',
			copyDoneLabel: 'Copiado',
			messageCta: 'Escribir a Sigstack',
			signalLinkMissing:
				'El enlace de Signal todavía no está configurado. Pregúntale a quien organiza tu grupo cómo escribirle a Sigstack por mensaje directo.',
			signalSearchUsername: 'Para abrir Sigstack en Signal, busca {username}.',
			missingCode:
				'No encontramos un código de vinculación en la dirección de esta página. Busca `!link <code>` en el correo de recibo de Stripe y luego manda ese comando en un mensaje directo con Sigstack.',
			portalCta: 'Administrar facturación',
			portalComingSoon: 'Administrar facturación (próximamente)',
			getStartedCta: 'Todos los pasos de configuración'
		},
		checkoutCancel: {
			title: 'Pago cancelado',
			lead: 'No se hizo ningún cobro ni se activó ningún acceso. Puedes elegir un plan cuando quieras.',
			eyebrow: 'Pago',
			plansCta: 'Volver a Planes',
			getStartedCta: 'Todos los pasos de configuración'
		},
		alpha: {
			title: 'Alfa',
			lead: 'Escribe tu código, agrega Sigstack a un grupo de Signal y actívalo con un solo comando.',
			eyebrow: 'Alfa',
			codeLabel: 'Código alfa',
			codePlaceholder: 'Escribe tu código',
			submitLabel: 'Continuar',
			errorEmpty: 'Escribe un código alfa para continuar.',
			errorTooLong:
				'Ese código es demasiado largo. Revisa el código que te dieron e inténtalo de nuevo.',
			linkHeading: 'Activa Sigstack en tu grupo',
			linkBody:
				'Abre Sigstack en Signal, toca su nombre y luego Añadir a un grupo. En ese grupo, pega y envía este comando.',
			copyLabel: 'Copiar comando',
			copyDoneLabel: 'Copiado',
			messageCta: 'Abrir Sigstack en Signal',
			signalLinkMissing:
				'En Signal, busca Sigstack por su nombre de usuario y agrégalo a un grupo. Luego pega y envía este comando en ese grupo.',
			signalSearchUsername: 'Para abrir Sigstack en Signal, busca {username}.',
			enableNext:
				'Después, todas las personas de ese grupo pueden usar Sigstack. Para activarlo en otro grupo, agrega Sigstack allí y envía el mismo comando.'
		}
	},
	ui: {
		trustLabel: 'Qué hace Sigstack',
		trust: [
			{
				title: 'Privado por hardware.',
				body: 'Funciona en un entorno de ejecución confiable (TEE). Compruébalo con `!verify`.'
			},
			{
				title: 'Traducción a tu manera.',
				body: 'Respuestas citadas en un solo chat, o un hilo para cada idioma.'
			},
			{
				title: 'Mensajes de voz a texto.',
				body: 'Una transcripción debajo de cada nota de voz, en el mismo grupo.'
			}
		],
		moreAbout: 'Más sobre {feature}',
		video: {
			title: 'Mira cómo funciona',
			lead: 'Un recorrido de dos minutos por la traducción, Language Threads, la transcripción y el hardware sellado que hay detrás.',
			languageNote: 'El video está en inglés, con subtítulos en inglés.',
			label: 'Video explicativo: cómo funciona Sigstack',
			captionsLabel: 'Subtítulos en inglés'
		},
		chatDemo: {
			caption:
				'Ejemplo de un chat grupal de Signal: Sigstack responde a cada mensaje con una traducción y publica una transcripción debajo de un mensaje de voz.',
			groupMeta: '24 miembros · Sigstack activo',
			voiceMessage: 'Mensaje de voz',
			voiceQuote: 'mensaje de voz',
			transcriptLabel: 'Transcripción:'
		},
		catalog: {
			calloutTitle: 'Cada función tiene su propia lista de idiomas.',
			calloutBody:
				'Language Threads admite más idiomas que la traducción automática en el chat. La traducción automática en el chat tiene que detectar el idioma de cada mensaje, por eso el euskera y el suajili solo están disponibles en Language Threads y con `!translate` manual.',
			showFor: 'Mostrar idiomas de',
			count: '{count} idiomas',
			inSignal: 'En Signal:',
			listLabel: 'Idiomas de {feature}',
			features: {
				threads: {
					label: 'Language Threads',
					hint: '`!translate-me-thread`, Bilingual Threads, `!list-langs`'
				},
				inChatAuto: {
					label: 'Traducción automática en el chat',
					hint: '`!translate-all-on`, `!translate-me-on`, `!list-langs-in-chat`'
				},
				manual: {
					label: 'Traducción manual (respuesta citada)',
					hint: 'Responde con `!translate <code>`, la misma lista que Language Threads'
				}
			}
		}
	},
	legalPrivacy: {
		title: 'Política de privacidad',
		updated: 'diciembre de 2026',
		sections: [
			{
				title: 'Quiénes somos',
				body: [
					'Sigstack es un bot de Signal para la traducción en grupos y la transcripción de voz, operado por Bread Cooperative DAO LLC, una DAO LLC sin fines de lucro registrada en la República de las Islas Marshall (n.º de registro 10204-25) (“nosotros”). Esta política explica qué información manejan Sigstack y este sitio web, por qué, y qué opciones tienes.',
					'Si tienes alguna pregunta sobre esta política o sobre tu información, escribe a contact@bread.coop.'
				]
			},
			{
				title: 'Cómo está diseñado Sigstack para protegerte',
				body: [
					'Sigstack funciona dentro de un entorno de ejecución confiable (TEE): hardware sellado donde los mensajes se descifran y se procesan en memoria cifrada que la empresa que aloja el servidor no puede leer. El servicio de traducción y transcripción que usa también funciona en hardware sellado. Puedes pedirle a Sigstack que demuestre qué código está ejecutando mandando !verify en un grupo.',
					'Sigstack no guarda un historial de tus mensajes. Lee un mensaje, hace la tarea que activaste, publica la respuesta y sigue con lo siguiente.'
				]
			},
			{
				title: 'Información que procesamos',
				body: 'Según las funciones que active un grupo, Sigstack maneja:',
				items: [
					'El texto de los mensajes en los grupos con la traducción activada, para poder traducirlo.',
					'Los mensajes de voz en los grupos con la transcripción activada, para poder convertirlos en texto. Los metadatos de Signal se eliminan del audio antes de transcribirlo.',
					'Los identificadores de Signal (ID de cuenta, números de teléfono cuando Signal los proporciona, ID de grupo y nombres visibles) necesarios para leer los mensajes y publicar respuestas.',
					'La configuración que eliges, como qué funciones están activas, tus idiomas y a qué Language Threads te uniste.',
					'Los registros de suscripción: tu plan, su estado y fecha de vencimiento, los grupos que activaste, un código de vinculación de un solo uso, y los ID de cliente y de suscripción de nuestro procesador de pagos.'
				]
			},
			{
				title: 'Información que no recopilamos',
				items: [
					'Un historial de tus mensajes, traducciones, transcripciones o mensajes de voz.',
					'Datos de tarjetas o cuentas bancarias. Los pagos los gestiona nuestro procesador de pagos, que solo nos envía los ID mencionados arriba.',
					'Datos de publicidad o seguimiento. Sigstack y este sitio web no tienen anuncios, analíticas ni cookies de seguimiento.'
				]
			},
			{
				title: 'Cómo usamos la información',
				items: [
					'Para ofrecer las funciones que tu grupo activó: traducción, Language Threads y transcripción.',
					'Para recordar tu configuración y qué grupos cubre tu suscripción.',
					'Para gestionar suscripciones, el estado de la facturación y las solicitudes de soporte.',
					'Para mantener el servicio funcionando y seguro, por ejemplo detectando abusos o fallas.'
				]
			},
			{
				title: 'Quién puede ver qué',
				items: [
					'Las personas de un grupo ven las respuestas, traducciones y transcripciones de Sigstack, igual que cualquier otro mensaje de ese grupo.',
					'El servicio que hace la traducción y la transcripción procesa el texto y el audio que recibe, en hardware sellado, y solo para devolver un resultado.',
					'Nuestro proveedor de alojamiento opera el servidor, pero no puede leer lo que pasa dentro del hardware sellado.',
					'Las personas que operan Sigstack pueden ver metadatos técnicos, como cuándo llegan los mensajes, su tamaño y los identificadores de Signal involucrados, pero no el contenido de los mensajes.',
					'No vendemos tu información ni la compartimos con fines publicitarios.'
				]
			},
			{
				title: 'Cuánto tiempo la conservamos',
				items: [
					'Los mensajes de texto y de voz se procesan en memoria y no se guardan después de enviar la respuesta.',
					'La configuración se conserva, cifrada, hasta que tú o tu grupo desactiven la función o quiten a Sigstack, o hasta que nos pidas que la eliminemos.',
					'Los registros de suscripción se conservan mientras tu suscripción esté activa y, después, durante el tiempo necesario para cumplir con obligaciones de facturación, contables y legales.',
					'Los registros técnicos se conservan solo el tiempo necesario para operar el servicio y mantenerlo seguro.'
				]
			},
			{
				title: 'Tus opciones y derechos',
				body: [
					'Puedes desactivar funciones en cualquier momento desde Signal, por ejemplo con !translate-me-off, !translate-all-off o !transcribe-off, y puedes quitar a Sigstack de un grupo. Puedes salir de un Language Thread con !leave.',
					'Según dónde vivas, puedes tener derecho a acceder a tu información, corregirla o eliminarla, a oponerte a cómo la usamos o limitarlo, y a presentar una queja ante una autoridad de protección de datos. Para hacer una solicitud, escribe a contact@bread.coop. Es posible que necesitemos confirmar que controlas la cuenta de Signal en cuestión.'
				]
			},
			{
				title: 'Este sitio web',
				body: 'Este sitio web es estático. Recuerda en tu navegador el tema y el idioma que elegiste, para que el sitio se vea como lo dejaste. Las fuentes se cargan desde Google Fonts, que recibe tu dirección IP cuando se carga la página. Las páginas de pago te llevan a nuestro procesador de pagos, y ahí se aplica su propia política de privacidad.'
			},
			{
				title: 'Menores de edad',
				body: 'Sigstack no está dirigido a menores de 13 años, ni a personas por debajo de la edad mínima para usar Signal donde vives, y no procesamos su información a sabiendas.'
			},
			{
				title: 'Cambios a esta política',
				body: 'Actualizaremos esta página cuando cambie la forma en que Sigstack maneja la información, y cambiaremos la fecha que aparece arriba. Si el cambio es importante, también lo anunciaremos a través de Sigstack o de este sitio web.'
			},
			{
				title: 'Contacto',
				body: 'Escribe a contact@bread.coop si tienes cualquier pregunta o solicitud sobre privacidad.'
			}
		]
	},
	legalRefund: {
		title: 'Política de reembolsos',
		updated: 'diciembre de 2026',
		sections: [
			{
				title: 'Resumen',
				body: 'Los pagos de Sigstack no son reembolsables una vez completados, salvo en los casos que se indican más abajo. Puedes cancelar un plan mensual o anual en cualquier momento.'
			},
			{
				title: 'Cancelar un plan mensual o anual',
				items: [
					'Al cancelar se detienen las renovaciones futuras. Mantienes el acceso hasta el final del mes o del año que ya pagaste.',
					'No reembolsamos la parte no usada de un periodo de facturación.',
					'Para cancelar, escribe a contact@bread.coop.'
				]
			},
			{
				title: 'La oferta vitalicia',
				items: [
					'El acceso vitalicio es una oferta limitada. Solo está disponible mientras aparezca en la página de Planes, y podemos terminarla en cualquier momento.',
					'Es una venta final: no es reembolsable, salvo en los casos que se indican más abajo.',
					'“Vitalicio” significa mientras Sigstack siga operando, con el mismo límite de grupos y el mismo uso razonable que los demás planes.'
				]
			},
			{
				title: 'Cuándo sí reembolsamos',
				items: [
					'Te cobramos dos veces, o te cobramos por error.',
					'Te cobramos después de que cancelaste.',
					'Sigstack nunca funcionó en tu grupo por un problema de nuestra parte, y nos avisas dentro de los 30 días posteriores al pago.',
					'La ley que se te aplica exige un reembolso.'
				]
			},
			{
				title: 'Cómo pedir un reembolso',
				body: [
					'Escribe a contact@bread.coop con la fecha del pago y el plan al que correspondía. Respondemos en unos pocos días hábiles. Los reembolsos aprobados se devuelven al método de pago original; tu banco decide cuánto tarda.',
					'Si algo salió mal, por favor contáctanos antes de disputar el cargo con tu banco, para que podamos resolverlo rápido.'
				]
			},
			{
				title: 'Cambios',
				body: 'Si cambiamos esta política, actualizaremos esta página y la fecha que aparece arriba. Los cambios no se aplican a los pagos hechos antes de ellos.'
			}
		]
	},
	legalTerms: {
		title: 'Términos del servicio',
		updated: 'diciembre de 2026',
		sections: [
			{
				title: 'Quiénes somos',
				body: 'Sigstack es operado por Bread Cooperative DAO LLC, una DAO LLC sin fines de lucro registrada en la República de las Islas Marshall (n.º de registro 10204-25). Contacto: contact@bread.coop.'
			},
			{
				title: 'Servicio',
				body: 'Sigstack se ofrece como una automatización de Signal para traducción y transcripción. Su disponibilidad depende de la implementación de quien lo opera.'
			},
			{
				title: 'Uso aceptable',
				body: 'No uses el bot para acosar, para incumplir los términos de Signal ni para procesar contenido ilegal. Quienes organizan los grupos son responsables de quiénes forman parte de ellos y del consentimiento.'
			},
			{
				title: 'Sin garantía',
				body: 'Las traducciones y transcripciones pueden tener errores. El servicio se ofrece tal cual, sin garantías de precisión ni de disponibilidad.'
			},
			{
				title: 'Cambios',
				body: 'Podemos actualizar estos términos cuando cambie el servicio. La fecha que aparece arriba indica cuándo se revisaron por última vez.'
			},
			{
				title: 'Pagos, renovaciones y reembolsos',
				body: 'Los planes mensuales y anuales se renuevan automáticamente hasta que los canceles. El plan vitalicio es una oferta limitada que se paga una sola vez; “vitalicio” significa mientras Sigstack siga operando. Los reembolsos se rigen por la Política de reembolsos.'
			},
			{
				title: 'Contacto',
				body: 'Escribe a contact@bread.coop si tienes preguntas sobre estos términos.'
			}
		]
	}
};
